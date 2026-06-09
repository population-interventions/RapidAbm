import tqdm
import numpy as np
import pandas as pd
import statsmodels.api as sm
import itertools
import subprocess
import os
import sys

import source.include.utilities as util
import source.spec_gen as spec_gen

modelName = sys.argv[1] if len(sys.argv) > 1 else 'main_r0_cal'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else '../../scratch'
outputDir = '../../results'

# This file implements the following algorithm to calculate R0:
# Initialise an empty data set of (R0, GTP) pairs
# Calculate R0s (see below) for guesses {0.2, 0.4, 0.6, 0.8, 1} and add them to the data set
# repeat 600 times
#    Generate new guess (see below)
#    Multiply the guess by a uniform draw from [0.995, 1.005]
#    If the guess is < 0.05 then replace it with a uniform draw from [0.1, 1.1]
#    Calculate the R0 (see below) of the guess and add it to our data set
# Generate new guess (see below) without variation as our final GTP
# 
# To generate a new guess
#    Weight each point of our (R0, GTP) data set by 1 / (1 + 1.8 * log(R0 / target_R0)^2)
#    Run a weighted general linear regression on the weighted table of (R0, GTP) pairs
#    Use the GTP that gives target_0 as the desired guess
# 
# To calculate the R0 from a guess
#    Generate a model spec with the GTP set to the guess
#    Set 1% of the population to be infected
#    Set secondary infections to be unable to infect anyone else
#    Run the model until the initial infections are complete
#    Count the number of new infections, divide it by the initial infections. This is the R0

def GetR0(outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	initCases = df['cur_infected'].iloc[0]
	causedCauses = df['agg_infected'].iloc[-1]
	return (causedCauses - initCases) / initCases


def EvaluateGuess(modelData, abmSpec, guesses, value):
	abmSpec['fixed_draws'] = False
	abmSpec['disease_params']['infectivity_mult'] = value
	specPath = '{}/{}'.format(scratchDir, modelName)
	specName = '{}_spec'.format(modelName)
	fullSpecPath = '{}/{}'.format(specPath, specName)
	util.WriteJsonFile(abmSpec, fullSpecPath)
	results = []
	for i in range(modelData['iterationsPerGuess']):
		if os.name == 'nt':
			exitCode = subprocess.check_call(['../target/release/rapid_abm.exe', fullSpecPath, str(i)], cwd='..')
			r0Path = '{}/{}/{}_spec/{}'.format(scratchDir, modelName, modelName, i)
		else:
			binPath = '{}/build/{}/release/rapid_abm'.format(scratchDir, modelName)
			outputPath = '{}/{}/output'.format(scratchDir, modelName)
			exitCode = subprocess.check_call([binPath, specName, str(i), outputPath, specPath], cwd='..')
			r0Path = '{}/{}/output/{}'.format(scratchDir, modelName, i)
		results.append(GetR0(r0Path))
	
	mean = np.average(results)
	print(value, mean)
	guesses[value] = {
		'results' : results,
		'mean' : mean,
	}
	df = pd.DataFrame({'mult' : value, 'r0' : mean}, index=[0])
	util.OutputToFile(df, '{}/{}/calibration'.format(outputDir, modelName))


def RunRegression(modelData, guesses):
	target = modelData['target']
	points = []
	for x, data in guesses.items():
		weight = 1 / (1 + modelData['proximityWeightScale'] * (np.log(target / data['mean']))**2)
		for y in data['results']:
			points.append((x, y, weight))
	df = pd.DataFrame(points, columns=['mult', 'r0', 'weight'])
	df = sm.add_constant(df)
	
	if modelData['logScale']:
		df['mult'] = np.log(df['mult'])
	depVariable = df['r0']
	dfParams = df[util.ListRemove(df.columns, ['r0', 'weight'])]
	
	model = sm.GLM(depVariable, dfParams, var_weights=df['weight'])
	results = model.fit(method='lbfgs')
	
	predicted_value = dfParams.mul(results.params).sum(axis=1)
	predicted_value.name = 'predict'
	
	targetMult = (target - results.params['const']) / results.params['mult']
	if modelData['logScale']:
		targetMult = np.exp(targetMult)
	return targetMult

guesses = {}

modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))

if 'abmName' in modelData:
	abmSpec = util.LoadJson('../model_specs/{}'.format(modelData['abmName']))
else:
	baseSpec = util.LoadJson('../model_specs/{}'.format(modelData['base_model']))
	abmSpec = spec_gen.CovertToR0Cal(baseSpec)

for guess in [(x + 1)*0.2 for x in range(5)]:
	EvaluateGuess(modelData, abmSpec, guesses, guess)

guessRange = modelData['guessRandomRange']
for i in tqdm.tqdm(range(modelData['iterations'])):
	rawGuess = RunRegression(modelData, guesses)
	nextGuess = rawGuess * (1 + np.random.uniform()*2*guessRange - guessRange)
	if nextGuess < 0.05:
		nextGuess = np.random.uniform() + 0.1
	EvaluateGuess(modelData, abmSpec, guesses, nextGuess)
	df = pd.DataFrame({'raw' : rawGuess, 'varied' : nextGuess}, index=[0])
	util.OutputToFile(df, '{}/output/{}/estimates'.format(outputDir, modelName))
	print("Guess", i, rawGuess, flush=True)

nextGuess = RunRegression(modelData, guesses)
print("Final Guess", nextGuess)



