import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util
import source.batch as batch


def MakeTertileHeatmap(dfData, name, conf):
	params = conf['rows'] + conf['columns']
	for param in params:
		dfParam = util.FilterOutIndexLevel(dfData, 'metric', param)
		paramQuantile = dfParam.quantile([0, 1/3, 2/3, 1], axis=1)
		print('param', param)
		print(paramQuantile)

def ProcessDrawFile(modelName, scratchDir, resultsPath):
	print("ProcessDrawFile")
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	if not util.Opt(modelData, ['output', 'results_processing']):
		return
	batchMap = batch.GetBatchIndexMapping(util.Opt(modelData, 'dimensions'), util.Opt(modelData, 'limit_runs'))
	dfData = pd.read_csv('{}/draws.csv'.format(resultsPath), index_col=list(range(1 + len(next(iter(batchMap.values()))))))
	
	for name, conf in util.Opt(modelData, ['output', 'heatmaps']).items():
		MakeTertileHeatmap(dfData, name, conf)