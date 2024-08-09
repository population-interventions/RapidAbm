import tqdm
import numpy as np
import pandas as pd
import statsmodels.api as sm
import itertools
import subprocess
import os
import sys

import source.include.utilities as util
import source.process as process

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_baseline'
iterations = int(sys.argv[2]) if len(sys.argv) > 2 else 10
scratchDir = sys.argv[3] if len(sys.argv) > 3 else '../output/scratch' #'../output'

def GetRunSummary(modelName, iterations):
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))
	r0Model = modelData['r0_model']
	unmitigatedModel = modelData['unmit_model']
	
	def GetDrawStats(draw):
		out = pd.concat([
			pd.Series({'r0' : process.GetR0('{}/{}/output/{}'.format(scratchDir, r0Model, draw))}), 
			process.GetUnmitigatedStats('{}/{}/output/{}'.format(scratchDir, unmitigatedModel, draw)), 
			process.GetInitStats('{}/{}/output/{}'.format(scratchDir, r0Model, draw))
		])
		out.name = 'draw_{}'.format(draw)
		return out
	
	drawData = []
	for i in tqdm.tqdm(range(iterations)):
		drawData.append(GetDrawStats(i))
	
	df = pd.DataFrame(drawData).transpose()
	return df

percentiles = [0.025, 0.1, 0.25, 0.5, 0.75, 0.9, 0.975]
df = GetRunSummary(modelName, iterations)
util.OutputToFile(df, '{}/{}/draws'.format(scratchDir, modelName))
util.OutputToFile(df.transpose().describe(percentiles).transpose(), '{}/{}/stats'.format(scratchDir, modelName))
util.OutputToFile(df.transpose().describe([x/100 for x in range(1, 100)]), '{}/{}/percentiles'.format(scratchDir, modelName))
