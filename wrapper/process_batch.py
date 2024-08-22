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

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_filter'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
resultsPath = '../output/{}'.format(modelName)

def GetRunSummary(modelName):
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	specPath = modelData['specs']['specPath']
	outPath = modelData['specs']['runOutPath']
	
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))
	r0Path = '{}/r0'.format(outPath)
	unmitPath = '{}/unmit'.format(outPath)
	
	def GetDrawStats(draw):
		out = pd.concat([
			pd.Series({'r0' : process.GetR0('{}/{}'.format(r0Path, draw))}), 
			process.GetFinalStats('{}/{}'.format(unmitPath, draw)), 
			process.GetInitStats('{}/{}'.format(r0Path, draw))
		])
		out.name = 'draw_{}'.format(draw)
		return out
	
	runList = [int(x) for x in util.ListDirPaths(unmitPath)]
	print(runList)
	
	drawData = []
	for i in tqdm.tqdm(runList):
		drawData.append(GetDrawStats(i))
	
	df = pd.DataFrame(drawData).transpose()
	return df

percentiles = [0.025, 0.1, 0.33, 0.5, 0.67, 0.9, 0.975]
df = GetRunSummary(modelName)

util.OutputToFile(df, '{}/draws'.format(resultsPath))
util.OutputToFile(df.transpose().describe(percentiles).transpose(), '{}/stats'.format(resultsPath))
util.OutputToFile(df.transpose().describe([x/100 for x in range(1, 100)]), '{}/percentiles'.format(resultsPath))
