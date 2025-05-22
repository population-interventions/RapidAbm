import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util
import source.batch as batch

def GetR0(outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	initCases = df['cur_infected'].iloc[0]
	causedCauses = df['agg_infected'].iloc[-1]
	return (causedCauses - initCases) / initCases


def GetPopulationDeathRate(outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	popSize = df['cur_healthy'].iloc[0] + df['cur_infected'].iloc[0]
	deaths = df['cur_dead'].iloc[-1]
	return deaths / popSize


def GetInitStats(outPath):
	df = pd.read_csv('{}/init_state.csv'.format(outPath), index_col=[0, 1, 2])
	df = df.reset_index()
	df['param'] = df['source'] + '/' + df['id'].astype(str) + '/' + df['param']
	df = df[['param', 'value']]
	df = df.set_index('param')
	out = df['value']
	return out


def CheckRunOutput(path, missing=False):
	good = True
	if not util.PathExists('{}/daily_output.csv'.format(path)):
		good = False
		if missing is not False:
			missing.append('{}/daily_output.csv'.format(path))
	if not util.PathExists('{}/init_state.csv'.format(path)):
		good = False
		if missing is not False:
			missing.append('{}/init_state.csv'.format(path))
	return good


def CheckDraw(draw, r0Path, unmitPath, batchPath, batchMap):
	missing = []
	if r0Path is not False:
		CheckRunOutput('{}/{}'.format(r0Path, draw), missing)
	if unmitPath is not False:
		CheckRunOutput('{}/{}'.format(unmitPath, draw), missing)
	
	if batchMap is not False:
		for index in batchMap.keys():
			CheckRunOutput('{}/{}/{}'.format(batchPath, index, draw), missing)
	
	if len(missing) == 0:
		return False
	return missing


def GetStageAndHospStats(df):
	data = {}
	for i in range(1, 6):
		data['stage_{}'.format(i)] = (df['stage'] >= i).sum()
	
	for i in [50, 150, 500, 1500]:
		data['hosp_{}'.format(i)] = (df['cur_hosp'] >= i).sum()
	output = pd.Series(data)
	return output


def GetAgeAggregation(modelData, output, name, spec, dfAge):
	dfAge = util.FilterOnMultiIndex(dfAge, {'start_day' : spec['start_days']}).groupby('outcome').sum().transpose()
	dfAge.index.name = 'age'
	dfMult = pd.read_csv('{}/{}'.format(modelData['data_path'], spec['file']), index_col=[0])
	dfAge.index = dfAge.index.astype(int)
	dfMult.index = dfMult.index.astype(int)
	aggOut = (dfAge[spec['metric']].astype(float) * dfMult[spec['column']]).dropna()
	if len(aggOut) != len(dfAge):
		print(dfAge[spec['metric']].astype(float))
		print(dfMult[spec['column']])
		print(aggOut)
		raise ValueError('GetAgeAggregation error')
	outData = {
		name : aggOut.sum(),
	}
	if util.OptExists(spec, 'post_add'):
		postName = spec['post_add']
		outData[name + '_plus_' + postName] = outData[name] + output[postName]
	output = pd.Series(outData)
	return output


def ProcessAgeAggregationTypes(modelData, output, outPath):
	df = pd.read_csv('{}/age_outputs.csv'.format(outPath), index_col=list(range(2)))
	aggSeriesList = []
	for name, spec in util.Opt(modelData, ['output', 'age_aggregation']).items():
		aggSeriesList.append(GetAgeAggregation(modelData, output, name, spec, df))
	return aggSeriesList


def GetFinalStats(modelData, outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	popSize = df['cur_healthy'].iloc[0] + df['cur_infected'].iloc[0]
	output = pd.Series({
		'IFR' : df['agg_dead'].iloc[-1] / max(1, (df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1])),
		'IFR_first' : df['agg_first_dead'].iloc[-1] / max(1, (df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1])),
		'PDR' : GetPopulationDeathRate(outPath),
		'peak_concurrent_prop' : df['cur_infected'].max() / popSize,
		'uninfected_prop' : df['cur_healthy'].iloc[-1] / popSize,
		'final_current_cases' : df['cur_infected'].iloc[-1],
		'finished' : df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1],
		'noticed' : df['agg_noticed'].iloc[-1],
		'tracked' : df['agg_tracked'].iloc[-1],
		'infected' : df['agg_infected'].iloc[-1],
		'sympt' : df['agg_symptomatic'].iloc[-1],
		'hosp' : df['agg_hosp'].iloc[-1],
		'icu' : df['agg_icu'].iloc[-1],
		'dead' : df['agg_dead'].iloc[-1],
		'vaccinated' : df['agg_vaccinated'].iloc[-1],
		'healthy_track' : df['agg_healthy_track'].iloc[-1],
		'haly_acute' : df['agg_haly_loss'].iloc[-1],
		'noticed_IR' : df['agg_noticed'].iloc[-1] / df['agg_infected'].iloc[-1],
		'tracked_IR' : df['agg_tracked'].iloc[-1] / df['agg_infected'].iloc[-1],
		'sympt_IR' : df['agg_symptomatic'].iloc[-1] / df['agg_infected'].iloc[-1],
		'hosp_IR' : df['agg_hosp'].iloc[-1] / df['agg_infected'].iloc[-1],
		'icu_IR' : df['agg_icu'].iloc[-1] / df['agg_infected'].iloc[-1],
		'finished_first' : df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1],
		'hosp_first' : df['agg_first_hosp'].iloc[-1],
		'dead_first' : df['agg_first_dead'].iloc[-1],
		'population' : popSize,
		'stage' : df['stage'].iloc[-1],
	})
	outputList = [output, GetStageAndHospStats(df)]
	output = pd.concat(outputList)
	if util.OptExists(modelData, ['output', 'age_aggregation']):
		outputList = [output] + ProcessAgeAggregationTypes(modelData, output, outPath)
		output = pd.concat(outputList)
	return output


def GetBatchStats(modelData, outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	popSize = df['cur_healthy'].iloc[0] + df['cur_infected'].iloc[0]
	output = pd.Series({
		'r_eff' : GetR0(outPath),
		'end_stage' : df['stage'].iloc[-1],
		'peak_concurrent_prop' : df['cur_infected'].max() / popSize,
		'PDR' : GetPopulationDeathRate(outPath),
		'IFR' : df['agg_dead'].iloc[-1] / max(1, (df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1])),
		'IFR_first' : df['agg_first_dead'].iloc[-1] / max(1, (df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1])),
		'uninfected_prop' : df['cur_healthy'].iloc[-1] / popSize,
		'finished' : df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1],
		'finished_first' : df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1],
		'hosp_first' : df['agg_first_hosp'].iloc[-1],
		'dead_first' : df['agg_first_dead'].iloc[-1],
		'infected' : df['agg_infected'].iloc[-1],
		'noticed' : df['agg_noticed'].iloc[-1],
		'tracked' : df['agg_tracked'].iloc[-1],
		'sympt' : df['agg_symptomatic'].iloc[-1],
		'hosp' : df['agg_hosp'].iloc[-1],
		'icu' : df['agg_icu'].iloc[-1],
		'dead' : df['agg_dead'].iloc[-1],
		'vaccinated' : df['agg_vaccinated'].iloc[-1],
		'healthy_track' : df['agg_healthy_track'].iloc[-1],
		'haly_acute' : df['agg_haly_loss'].iloc[-1],
		'noticed_IR' : df['agg_noticed'].iloc[-1] / df['agg_infected'].iloc[-1],
		'tracked_IR' : df['agg_tracked'].iloc[-1] / df['agg_infected'].iloc[-1],
		'sympt_IR' : df['agg_symptomatic'].iloc[-1] / df['agg_infected'].iloc[-1],
		'hosp_IR' : df['agg_hosp'].iloc[-1] / df['agg_infected'].iloc[-1],
		'icu_IR' : df['agg_icu'].iloc[-1] / df['agg_infected'].iloc[-1],
	})
	outputList = [output, GetStageAndHospStats(df)]
	output = pd.concat(outputList)
	if util.OptExists(modelData, ['output', 'age_aggregation']):
		outputList = [output] + ProcessAgeAggregationTypes(modelData, output, outPath)
		output = pd.concat(outputList)
	return output


def GetAllBatchStats(modelData, batchMap, draw, outPath):
	outList = []
	for index, point in batchMap.items():
		out = GetBatchStats(modelData, '{}/{}/{}'.format(outPath, index, draw))
		out.name = 'out'
		for dim, value in point.items():
			out = util.AddIndexLevel(out, dim, value)
		if isinstance(out, pd.Series):
			outList.append(out)
		else:
			outList.append(out['out'])
	allBatch = pd.concat(outList)
	return allBatch


def GetAlignedSeries(fine, dfList, indexOrder):
	for df in dfList:
		df = df.reorder_levels(indexOrder)
		fine.append(df[df.columns[0]])
	out = pd.concat(fine)
	return out


def MakeFullMetricCompare(batchData, batchMap, metric):
	compare_agg = batchData.groupby(level=[0, metric]).mean()
	for dimension in util.ListRemove(list(batchMap.values())[0].keys(), metric):
		compare_agg = util.AddIndexLevel(compare_agg, dimension, 'agg')
	if isinstance(compare_agg, pd.Series):
		compare_agg = compare_agg.to_frame()
	return compare_agg


def MakeCompareOutput(batchData, conf, name, batchMap, fullMetricCompare):
	base = util.FilterOutIndexLevel(batchData, conf['index'], conf['base'])
	compare = util.FilterOutIndexLevel(batchData, conf['index'], conf['intervention'])
	
	ratios = (compare[conf['ratios']] / base[conf['ratios']]).replace([np.inf, -np.inf], 0).fillna(1)
	deltas = (compare[conf['deltas']] - base[conf['deltas']]).replace([np.inf, -np.inf], 0).fillna(1)
	
	if isinstance(ratios.index, pd.MultiIndex):
		canCompare = True
		renameMap = {k : 'ratio_' + k + '_' + name for k in ratios.index.levels[0]}
		ratios.index = ratios.index.set_levels(ratios.index.levels[0].map(renameMap), level=0)
		renameMap = {k : 'delta_' + k + '_' + name for k in deltas.index.levels[0]}
		deltas.index = deltas.index.set_levels(deltas.index.levels[0].map(renameMap), level=0)
	else:
		canCompare = False
		metricNames = list(set(list(ratios.reset_index()['metric'])))
		ratios = ratios.rename({k : 'ratio_' + k + '_' + name for k in metricNames})
		deltas = deltas.rename({k : 'delta_' + k + '_' + name for k in metricNames})
	
	ratios = util.AddIndexLevel(ratios, conf['index'], 'agg_{}_{}'.format(conf['base'][:2], conf['intervention'][:2]))
	deltas = util.AddIndexLevel(deltas, conf['index'], 'agg_{}_{}'.format(conf['base'][:2], conf['intervention'][:2]))
	
	ratios_agg = ratios.groupby(level='metric').mean()
	deltas_agg = deltas.groupby(level='metric').mean()
	for dimension in list(batchMap.values())[0].keys():
		ratios_agg = util.AddIndexLevel(ratios_agg, dimension, 'agg')
		deltas_agg = util.AddIndexLevel(deltas_agg, dimension, 'agg')
	
	indexOrder = ['metric'] + list(list(batchMap.values())[0].keys())
	outList = [ratios, deltas, ratios_agg, deltas_agg]
	if fullMetricCompare and canCompare:
		outList.append(MakeFullMetricCompare(batchData, batchMap, conf['index']))
	out = GetAlignedSeries([batchData], outList, indexOrder)
	return out


def GetAcceptProp(draw, dataPath, searchOffset, maxValue, minValue, ValueFunc):
	accepted = 0
	rejected = 0
	while draw >= 0:
		if CheckRunOutput('{}/{}'.format(dataPath, draw)):
			value = ValueFunc('{}/{}'.format(dataPath, draw))
			if util.InsideOptionalBound(value, minValue, maxValue):
				accepted = accepted + 1
			else:
				rejected = rejected + 1
		draw = draw - searchOffset
	return accepted / (rejected + accepted), rejected


def GetDrawStats(draw, modelData, r0Path, unmitPath, batchPath, batchMap, compareOut):
	if r0Path is not False:
		r0Data = pd.Series({'r0' : GetR0('{}/{}'.format(r0Path, draw))})
		searchOffset = util.Opt(modelData, 'r0_search_offset', 10000)
		maxValue = util.Opt(modelData, 'maximum_r0')
		minValue = util.Opt(modelData, 'minimum_r0')
		r0AcceptProp, r0Rejected = GetAcceptProp(draw, r0Path, searchOffset, maxValue, minValue, GetR0)
	else:
		r0Data = pd.Series()
		r0AcceptProp = 0
		r0Rejected = 0
	
	if unmitPath is not False:
		unmitData = GetFinalStats(modelData, '{}/{}'.format(unmitPath, draw))
		searchOffset = util.Opt(modelData, 'r0_search_offset', 10000)
		maxValue = util.Opt(modelData, 'maximum_pdr')
		minValue = util.Opt(modelData, 'minimum_pdr')
		unmitAcceptProp, unmitRejected = GetAcceptProp(draw, unmitPath, searchOffset, maxValue, minValue, GetPopulationDeathRate)
	else:
		unmitData = pd.Series()
		unmitAcceptProp = 0
		unmitRejected = 0
	
	acceptData = pd.Series({
		'accepted_prop_r0' : r0AcceptProp,
		'accepted_prop_pdr' : unmitAcceptProp,
		'rejected_r0' : r0Rejected,
		'rejected_pdr' : unmitRejected,
	})
	
	if batchMap is not False:
		initData = GetInitStats('{}/{}/{}'.format(batchPath, next(iter(batchMap.keys())), draw))
	elif r0Path is not False:
		initData = GetInitStats('{}/{}'.format(r0Path, draw))
	else:
		initData = GetInitStats('{}/{}'.format(unmitPath, draw))
	
	if batchMap is not False:
		batchData = GetAllBatchStats(modelData, batchMap, draw, batchPath)
		batchData.name = 'draw_{}'.format(draw)
		if isinstance(batchData.index, pd.MultiIndex):
			batchData.index = batchData.index.set_names('metric', level=0)
		else:
			batchData.index = batchData.index.set_names('metric')
		if compareOut is not False:
			fullForIndex = {}
			for name, conf in compareOut.items():
				batchData = MakeCompareOutput(batchData, conf, name, batchMap, not util.Opt(fullForIndex, conf['index']))
				fullForIndex[conf['index']] = True
	else:
		batchData = pd.Series()
	
	out = pd.concat([r0Data, acceptData, unmitData, initData])
	out.name = 'draw_{}'.format(draw)
	batchData.name = 'draw_{}'.format(draw)
	return out, batchData


def GetRunSummary(modelName, scratchDir, ignoreBroken):
	print("GetRunSummary")
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	if 'data_path' not in modelData:
		modelData['data_path'] = '..'
	specPath = modelData['specs']['specPath']
	outPath = modelData['specs']['runOutPath']
	
	runList = [int(x) for x in util.ListDirPaths('{}/filtered_runs'.format(outPath))]
	batchMap = batch.GetBatchIndexMapping(util.Opt(modelData, 'dimensions'), util.Opt(modelData, 'limit_runs'))
	hasR0 = util.Opt(modelData, ['specs', 'r0']) is not False
	hasUnmit = util.Opt(modelData, ['specs', 'unmit']) is not False
	compareOut = util.Opt(modelData, ['output', 'comparisons'])
	
	r0Path = '{}/r0'.format(outPath) if hasR0 else False
	unmitPath = '{}/unmit'.format(outPath) if hasUnmit else False
	batchPath = '{}/main'.format(outPath) if batchMap else False
	
	print("Checking output files")
	print("batchMap", list(batchMap.keys()))
	brokenRuns = {}
	for i in tqdm.tqdm(runList):
		missingFiles = CheckDraw(i, r0Path, unmitPath, batchPath, batchMap)
		if missingFiles is not False:
			brokenRuns[i] = missingFiles
	
	if len(brokenRuns.keys()) > 0:
		print("Broken runs:", ",".join(str(k) for k in brokenRuns.keys()))
		print("Files", brokenRuns)
		if ignoreBroken is not True:
			return False
		runList = util.ListRemove(runList, list(brokenRuns.keys()))
	
	drawData = []
	batchData = []
	for i in tqdm.tqdm(runList):
		drawOut, batchOut = GetDrawStats(i, modelData, r0Path, unmitPath, batchPath, batchMap, compareOut)
		drawData.append(drawOut)
		if batchPath is not False:
			batchData.append(batchOut)
	
	dfOut = pd.DataFrame(drawData).transpose()
	if batchPath is not False:
		dfBatch = pd.DataFrame(batchData).transpose()
		for dimension in list(batchMap.values())[0].keys():
			dfOut = util.AddIndexLevel(dfOut, dimension, 'draw')
		
		if isinstance(dfOut.index, pd.MultiIndex):
			dfOut.index = dfOut.index.set_names('metric', level=0)
		else:
			dfOut.index = dfOut.index.set_names('metric')
		dfOut = pd.concat([dfOut, dfBatch])
		dfOut = util.IndexToBack(dfOut, 'metric')
	else:
		dfOut.index.name = 'metric'
	return dfOut
