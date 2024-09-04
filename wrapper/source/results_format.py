import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util
import source.batch as batch


def MakeTertileHeatmap(dfData, name, conf):
	params = util.DictMerge(conf['rows'], conf['columns'])
	dfFiltered = dfData.copy().transpose()
	dfIndex = dfFiltered.index.to_frame()
	for name, spec in params.items():
		dfParam = util.FilterOutIndexLevel(dfData, 'metric', spec['raw'])
		paramQuantile = dfParam.quantile([0, 1/3, 2/3, 1], axis=1)
		bottomBreak = paramQuantile.iloc[0].item()
		lowerBreak = paramQuantile.iloc[1].item()
		upperBreak = paramQuantile.iloc[2].item()
		topBreak = paramQuantile.iloc[3].item()
		
		num_format = util.Opt(spec, 'num_format', '')
		outStr = '({' + num_format + '} to {' + num_format + '})'
		
		dfParam = dfParam.transpose()
		dfParam = dfParam[dfParam.columns[0]]
		dfTert = dfParam.copy()
		dfTert[dfParam <= topBreak] = outStr.format(bottomBreak, lowerBreak)
		dfTert[dfParam <= upperBreak] = outStr.format(lowerBreak, upperBreak)
		dfTert[dfParam <= lowerBreak] = outStr.format(upperBreak, topBreak)
		dfIndex[name] = dfTert
	dfFiltered.index = pd.MultiIndex.from_frame(dfIndex)
	dfFiltered = dfFiltered.transpose()
	dfFiltered = util.FilterOutIndexLevel(dfFiltered, 'metric', conf['metric'])
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'agg')
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'draw')
	
	dfBau = util.FilterOutIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['bau']).mean()
	dfInt = util.FilterOutIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['int']).mean()
	
	dfResult = dfBau - dfInt
	dfResult = dfResult.groupby(util.ListRemove(dfResult.index.names, 0)).mean()
	for name in conf['columns'].keys():
		dfResult = dfResult.unstack(name)
	print(dfResult)


def ProcessDrawFile(modelName, scratchDir, resultsPath):
	print("ProcessDrawFile")
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	if not util.Opt(modelData, ['output', 'results_processing']):
		return
	batchMap = batch.GetBatchIndexMapping(util.Opt(modelData, 'dimensions'), util.Opt(modelData, 'limit_runs'))
	dfData = pd.read_csv('{}/draws.csv'.format(resultsPath), index_col=list(range(1 + len(next(iter(batchMap.values()))))))
	
	for name, conf in util.Opt(modelData, ['output', 'tertile_heatmaps'], {}).items():
		MakeTertileHeatmap(dfData, name, conf)