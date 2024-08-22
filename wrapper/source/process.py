import numpy as np
import pandas as pd
import tqdm

import source.include.utilities as util

def GetR0(outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	initCases = df['cur_infected'].iloc[0]
	causedCauses = df['agg_infected'].iloc[-1]
	return (causedCauses - initCases) / initCases


def GetInitStats(outPath):
	df = pd.read_csv('{}/init_state.csv'.format(outPath), index_col=[0, 1, 2])
	df = df.reset_index()
	df['param'] = df['param'].replace({
		"infectivity" : "infectivity_reduction",
		"disease" : "disease_protection",
		"symptomatic" : "symptomatic_protection",
		"hosp" : "hosp_protection",
		"fatality" : "fatality_protection",
		"hosp_to_death_odds" : "hosp_to_death_prot_odds",
		"infectivity_wane_log_odds" : "prot_wane_lnodds_per_day",
	})
	df = df[['param', 'value']]
	df = df.set_index('param')
	df = df.loc[[
		'peak_strength', 'start_day', 'symptomatic_day', 'sympt_to_end',
		'peak_day', 'end_day', 'infectious_period',
		'infectious_peak_prop', 'pre_symptomatic_prop', 'asymptomatic_risk_10', 'asymptomatic_risk_90',
		'hosp_risk_10', 'hosp_risk_90', 'icu_risk_given_hosp', 'hosp_days', 'fatality_risk_10',
		'fatality_risk_90', 'infectivity_reduction', 'disease_protection', 'symptomatic_protection',
		'hosp_protection', 'fatality_protection', 'hosp_to_death_prot_odds', 'prot_wane_lnodds_per_day'
	]]
	out = df['value']
	return out


def GetFinalStats(outPath):
	df = pd.read_csv('{}/daily_output.csv'.format(outPath), index_col=[0])
	popSize = df['cur_healthy'].iloc[0] + df['cur_infected'].iloc[0]
	output = pd.Series({
		'IFR' : df['agg_dead'].iloc[-1] / (df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1]),
		'IFR_first' : df['agg_first_dead'].iloc[-1] / (df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1]),
		'peak_concurrent_prop' : df['cur_infected'].max() / popSize,
		'uninfected_prop' : df['cur_healthy'].iloc[-1] / popSize,
		'final_current_cases' : df['cur_infected'].iloc[-1],
		'finished' : df['agg_recovered'].iloc[-1] + df['agg_dead'].iloc[-1],
		'hosp' : df['agg_hosp'].iloc[-1],
		'dead' : df['agg_dead'].iloc[-1],
		'finished_first' : df['agg_first_recovered'].iloc[-1] + df['agg_first_dead'].iloc[-1],
		'hosp_first' : df['agg_first_hosp'].iloc[-1],
		'dead_first' : df['agg_first_dead'].iloc[-1],
		'population' : popSize,
	})
	return output

def GetDrawStats(draw, r0Path, unmitPath):
	if r0Path is not False:
		r0Data = pd.Series({'r0' : GetR0('{}/{}'.format(r0Path, draw))})
	else:
		r0Data = pd.Series()
	
	if unmitPath is not False:
		unmitData = GetFinalStats('{}/{}'.format(unmitPath, draw))
	else:
		unmitData = pd.Series()
	
	if r0Path is not False:
		initData = GetInitStats('{}/{}'.format(r0Path, draw))
	else:
		initData = GetInitStats('{}/{}'.format(unmitPath, draw))
	
	out = pd.concat([r0Data, unmitData, initData])
	out.name = 'draw_{}'.format(draw)
	return out


def GetRunSummary(modelName, scratchDir):
	modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
	specPath = modelData['specs']['specPath']
	outPath = modelData['specs']['runOutPath']
	
	hasR0 = util.Opt(modelData, ['specs', 'r0']) is not False
	hasUnmit = util.Opt(modelData, ['specs', 'unmit']) is not False
	r0Path = '{}/r0'.format(outPath) if hasR0 else False
	unmitPath = '{}/unmit'.format(outPath) if hasUnmit else False
	
	
	runList = [int(x) for x in util.ListDirPaths(unmitPath if hasUnmit else r0Path)]
	print(runList)
	
	drawData = []
	for i in tqdm.tqdm(runList):
		drawData.append(GetDrawStats(i, r0Path, unmitPath))
	
	df = pd.DataFrame(drawData).transpose()
	return df