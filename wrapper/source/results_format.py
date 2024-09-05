import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util
import source.batch as batch


def GetTertileFilter(dfData, spec):
	dfParam = util.FilterOutIndexLevel(dfData, 'metric', spec['tertile'])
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
	dfTert[dfParam <= topBreak] = outStr.format(upperBreak, topBreak)
	dfTert[dfParam <= upperBreak] = outStr.format(lowerBreak, upperBreak)
	dfTert[dfParam <= lowerBreak] = outStr.format(bottomBreak, lowerBreak)
	return dfTert


def MakeHeatmap(dfData, name, conf):
	params = util.DictMerge(conf['rows'], conf['columns'])
	dfFiltered = dfData.copy().transpose()
	dfIndex = dfFiltered.index.to_frame()
	dfScenarioIndex = dfFiltered.index.to_frame()
	for row, spec in params.items():
		if 'tertile' in spec:
			dfIndex[row] = GetTertileFilter(dfData, spec)
	
	dfFiltered.index = pd.MultiIndex.from_frame(dfIndex)
	dfFiltered = dfFiltered.transpose()
	dfFiltered = util.FilterOutIndexLevel(dfFiltered, 'metric', conf['metric'])
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'agg')
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'draw')
	
	for row, spec in params.items():
		if util.Opt(spec, 'scenario') is True:
			dfFiltered = dfFiltered.unstack(row)
	
	if util.OptExists(conf, 'compare_strata'):
		dfBau = util.FilterOnIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['bau']).mean()
		dfInt = util.FilterOnIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['int']).mean()
		dfResult = dfInt - dfBau
	else:
		dfResult = dfFiltered
		if isinstance(dfResult, pd.DataFrame):
			dfResult = dfResult.mean()
	dfResult = dfResult.groupby(util.ListRemove(dfResult.index.names, 0)).mean()
	for row in conf['columns'].keys():
		dfResult = dfResult.unstack(row)
	dfResult = util.AddColLevel(dfResult, 'metric', conf['metric'], toTopLevel=True).fillna(0)
	print('name:', name)
	with pd.option_context('display.max_rows', None, 'display.max_columns', None):
		print(dfResult)
	print('')
	return dfResult


def ProcessDrawFile(modelName, scratchDir, resultsPath):
	print("ProcessDrawFile")
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	if not util.Opt(modelData, ['output', 'results_processing']):
		return
	batchMap = batch.GetBatchIndexMapping(util.Opt(modelData, 'dimensions'), util.Opt(modelData, 'limit_runs'))
	dfData = pd.read_csv('{}/draws.csv'.format(resultsPath), index_col=list(range(1 + len(next(iter(batchMap.values()))))))
	
	for name, conf in util.Opt(modelData, ['output', 'heatmaps'], {}).items():
		heatmap = MakeHeatmap(dfData, name, conf)
		util.OutputToFile(heatmap, '{}/heatmaps/{}_{}'.format(resultsPath, name, conf['metric']))

