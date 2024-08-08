import tqdm
import numpy as np
import pandas as pd
import statsmodels.api as sm
import itertools
import subprocess
import os
import sys

import source.include.utilities as util

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_baseline'
iterations = int(sys.argv[2]) if len(sys.argv) > 2 else 10
scratchDir = sys.argv[3] if len(sys.argv) > 3 else '../output/scratch' #'../output'

def GetR0(modelName, draw):
	df = pd.read_csv('{}/{}/output/{}/daily_output.csv'.format(scratchDir, modelName, draw), index_col=[0])
	initCases = df['cur_infected'].iloc[0]
	causedCauses = df['agg_infected'].iloc[-1]
	return (causedCauses - initCases) / initCases


def GetInitStats(modelName, draw):
	df = pd.read_csv('{}/{}/output/{}/init_state.csv'.format(scratchDir, modelName, draw), index_col=[0, 1, 2])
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


def GetUnmitigatedStats(modelName, draw):
	df = pd.read_csv('{}/{}/output/{}/daily_output.csv'.format(scratchDir, modelName, draw), index_col=[0])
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


def GetOutputPath(modelName):
	return '{}/{}'.format(scratchDir, modelName)

def GetRunSummary(modelName, iterations):
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))
	r0Model = modelData['r0_model']
	unmitigatedModel = modelData['unmit_model']
	
	def GetDrawStats(draw):
		out = pd.concat([
			pd.Series({'r0' : GetR0(r0Model, draw)}), 
			GetUnmitigatedStats(unmitigatedModel, draw), 
			GetInitStats(r0Model, draw)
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
