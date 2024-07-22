import tqdm
import numpy as np
import pandas as pd
import statsmodels.api as sm
import itertools
import subprocess
import os

import source.include.utilities as util


modelName = 'r0_cal'


def GetR0(outPath):
	df = pd.read_csv('{}daily_output.csv'.format(outPath), index_col=[0])
	initCases = df['cur_infected'].iloc[0]
	causedCauses = df['agg_infected'].iloc[-1]
	return causedCauses / initCases


def GetOutputPath(modelName, seedIndex):
	return '../output/{}/{}/'.format(modelName, seedIndex)


def EvaluateGuess(modelData, abmSpec, abmName, guesses, value):
	abmSpec['disease_params']['infectivity_mult'] = value
	util.WriteJsonFile(abmSpec, '../model_specs/gen/{}'.format(abmName))
	results = []
	for i in tqdm.tqdm(range(modelData['iterationsPerGuess'])):
		exitCode = subprocess.check_call(['../target/release/rapid_abm.exe', 'gen/{}'.format(abmName), str(i)], cwd='..')
		results.append(GetR0(GetOutputPath('gen/{}'.format(abmName), i)))
	guesses[value] = results
	
	mean = np.average(results)
	df = pd.DataFrame({'mult' : value, 'r0' : mean}, index=[0])
	util.OutputToFile(df, '../output/{}/calibration'.format(modelName))
	print(value, mean)


def RunRegression(modelData, guesses):
	target = modelData['target']
	data = []
	for x, yList in guesses.items():
		for y in yList:
			data.append((x, y))
	df = pd.DataFrame(data, columns=['mult', 'r0'])
	df = sm.add_constant(df)
	
	df['mult'] = np.log(df['mult'])
	depVariable = df['r0']
	dfParams = df[util.ListRemove(df.columns, 'r0')]
	
	model = sm.GLM(depVariable, dfParams)
	results = model.fit(method='lbfgs')
	
	predicted_value = dfParams.mul(results.params).sum(axis=1)
	predicted_value.name = 'predict'
	
	targetMult = np.exp((target - results.params['const']) / results.params['mult'])
	return targetMult

guesses = {}

modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))
abmName = modelData['abmName']
abmSpec = util.LoadJson('../model_specs/{}'.format(abmName))

for guess in modelData['initialGuesses']:
	EvaluateGuess(modelData, abmSpec, abmName, guesses, guess)

while True:
	nextGuess = RunRegression(modelData, guesses)
	EvaluateGuess(modelData, abmSpec, abmName, guesses, nextGuess)



