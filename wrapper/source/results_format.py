import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util
import source.batch as batch


def GetTertileDrawFilter(dfData, spec):
	dfParam = util.KeepIfIndexContains(dfData, 'draw')
	dfParam = util.FilterOutIndexLevel(dfParam, 'metric', spec['tertile'])
	paramQuantile = dfParam.quantile([0, 1/3, 2/3, 1], axis=1)
	bottomBreak = paramQuantile.iloc[0].item()
	lowerBreak = paramQuantile.iloc[1].item()
	upperBreak = paramQuantile.iloc[2].item()
	topBreak = paramQuantile.iloc[3].item()
	
	num_format = util.Opt(spec, 'num_format', '')
	num_percent = util.Opt(spec, 'num_percent')
	if num_percent:
		outStr = '{' + num_format + '}% to {' + num_format + '}%'
	else:
		outStr = '{' + num_format + '} to {' + num_format + '}'
		
	dfParam = dfParam.transpose()
	dfParam = dfParam[dfParam.columns[0]]
	dfTert = dfParam.copy()
	if num_percent:
		dfTert[dfParam <= topBreak] = outStr.format(100*upperBreak, 100*topBreak)
		dfTert[dfParam <= upperBreak] = outStr.format(100*lowerBreak, 100*upperBreak)
		dfTert[dfParam <= lowerBreak] = outStr.format(100*bottomBreak, 100*lowerBreak)
	else:
		dfTert[dfParam <= topBreak] = outStr.format(upperBreak, topBreak)
		dfTert[dfParam <= upperBreak] = outStr.format(lowerBreak, upperBreak)
		dfTert[dfParam <= lowerBreak] = outStr.format(bottomBreak, lowerBreak)
		
	return dfTert


def GetFixedCategoryDrawFilter(dfData, spec):
	num_format = util.Opt(spec, 'num_format', '')
	num_percent = util.Opt(spec, 'num_percent')
	if num_percent:
		outStr = '{' + num_format + '}% to {' + num_format + '}% ({:.2f}%)'
	else:
		outStr = '{' + num_format + '} to {' + num_format + '} ({:.2f}%)'
	
	dfParam = util.KeepIfIndexContains(dfData, 'draw')
	dfParam = util.FilterOutIndexLevel(dfParam, 'metric', spec['fixedCategory'])
	
	dfParam = dfParam.transpose()
	dfParam = dfParam[dfParam.columns[0]]
	dfCategory = dfParam.copy()
	slices = util.Opt(spec, 'slices')
	sliceCount = len(slices)
	for i in range(sliceCount - 1):
		topBreak = slices[sliceCount - i - 1]
		bottomBreak = slices[sliceCount - i - 2]
		catFilter = (dfParam >= bottomBreak) & (dfParam < topBreak)
		catPercent = 100 * catFilter.sum() / len(dfParam)
		if num_percent:
			dfCategory[catFilter] = outStr.format(100*bottomBreak, 100*topBreak, catPercent)
		else:
			dfCategory[catFilter] = outStr.format(bottomBreak, topBreak, catPercent)
	
	return dfCategory


def MakeHeatmap(dfData, name, conf):
	params = util.DictMerge(conf['rows'], conf['columns'])
	dfFiltered = dfData.copy().transpose()
	dfIndex = dfFiltered.index.to_frame()
	dfScenarioIndex = dfFiltered.index.to_frame()
	for row, spec in params.items():
		if 'tertile' in spec:
			dfIndex[row] = GetTertileDrawFilter(dfData, spec)
		elif 'fixedCategory' in spec:
			dfIndex[row] = GetFixedCategoryDrawFilter(dfData, spec)
	
	dfFiltered.index = pd.MultiIndex.from_frame(dfIndex)
	dfFiltered = dfFiltered.transpose()
	dfFiltered = util.FilterOutIndexLevel(dfFiltered, 'metric', conf['metric'])
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'agg')
	dfFiltered = util.RemoveFromIndex(dfFiltered, 'draw')
	
	for row, spec in params.items():
		if util.OptExists(spec, 'scenario'):
			dfFiltered = dfFiltered.unstack(spec['scenario'])

	for row, spec in params.items():
		if util.OptExists(spec, 'scenario'):
			replace = {spec['scenario'] : row}
			dfFiltered.index.names = util.ListReplace(dfFiltered.index.names, replace)
			if not isinstance(dfFiltered, pd.Series):
				dfFiltered.columns.names = util.ListReplace(dfFiltered.columns.names, replace)
	
	if util.OptExists(conf, 'compare_strata'):
		dfBau = util.FilterOnIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['bau']).mean()
		dfInt = util.FilterOnIndexLevel(dfFiltered, conf['compare_strata']['name'], conf['compare_strata']['int']).mean()
		dfResult = dfInt - dfBau
		if util.Opt(conf, ['compare_strata', 'negate']):
			dfResult = dfResult * -1
	else:
		dfResult = dfFiltered
		if isinstance(dfResult, pd.DataFrame):
			dfResult = dfResult.mean()
	
	if util.OptExists(conf, 'mult'):
		dfResult = dfResult * util.Opt(conf, 'mult')
	dfResult = dfResult.groupby(util.ListRemove(dfResult.index.names, 0)).mean()
	for row in conf['columns'].keys():
		dfResult = dfResult.unstack(row)
	dfResult = util.AddColLevel(dfResult, 'metric', conf['metric'], toTopLevel=True)
	
	print('name:', name)
	#with pd.option_context('display.max_rows', None, 'display.max_columns', None):
	print(dfResult.fillna('No Draws'))
	print('')
	return dfResult


def PostProcess(dfData, name, spec):
	points = {}
	for i, row in enumerate(spec['points']):
		df = util.FilterOnIndexLevel(dfData, 'metric', row)
		df = util.SetNamesInIndex(df, 'metric', name)
		if util.Opt(spec, 'method') == 'logOdds':
			df = df / (1 - df)
			df = np.log(df)
		points[i] = df
	df = points[0]*(1 - spec['prop']) + points[1] * spec['prop']
	if util.Opt(spec, 'method') == 'logOdds':
		df = np.exp(df)
		df = df / (1 + df)
	dfData = pd.concat([df, dfData])
	return dfData


def ProcessDrawFile(modelName, scratchDir, resultsPath):
	print("ProcessDrawFile")
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	if not util.Opt(modelData, ['output', 'results_processing']):
		return
	batchMap = batch.GetBatchIndexMapping(util.Opt(modelData, 'dimensions'), util.Opt(modelData, 'limit_runs'))
	dfData = pd.read_csv('{}/draws.csv'.format(resultsPath), index_col=list(range(1 + len(next(iter(batchMap.values()))))))
	
	for name, conf in util.Opt(modelData, ['output', 'post_processing'], {}).items():
		dfData = PostProcess(dfData, name, conf)
	
	for name, conf in util.Opt(modelData, ['output', 'heatmaps'], {}).items():
		multAppend = ""
		if util.OptExists(conf, 'mult'):
			multAppend = '_mult{}'.format(util.Opt(conf, 'mult'))
		fileName = '{}/heatmaps/{}_{}{}'.format(resultsPath, name, conf['metric'], multAppend)
		heatmap = MakeHeatmap(dfData, name, conf)
		util.OutputToFile(heatmap, fileName)
		if util.OptExists(conf, 'prettySigFigs'):
			if isinstance(util.Opt(conf, 'prettySigFigs'), list):
				for figs in util.Opt(conf, 'prettySigFigs'):
					pretty = util.PrettyRoundDf(heatmap, figs).fillna('No Draws')
					util.OutputToFile(pretty, fileName)
			else:
				pretty = util.PrettyRoundDf(heatmap, util.Opt(conf, 'prettySigFigs')).fillna('No Draws')
				util.OutputToFile(pretty, fileName)

