
import pandas as pd
import source.include.utilities as util
import source.abm as abm
import source.process as process

def WriteFilterLog(data, attempt, logPath):
	dfLog = pd.DataFrame(data, index = [attempt])
	util.OutputToFile(dfLog, logPath)
	return attempt + 1


def RunR0(
		baseIndex, paramDraw, modelName, modelData, scratchDir,
		specPath, outPath, logPath, attempt=0):
	lower_r0 = util.Opt(modelData, 'minimum_r0')
	upper_r0 = util.Opt(modelData, 'maximum_r0')
	r0 = False
	while r0 is False or not util.InsideOptionalBound(r0, lower_r0, upper_r0):
		if r0 is not False:
			attempt = WriteFilterLog({
				'filter' : 'r0',
				'value' : r0,
				'draw' : paramDraw,
				'success' : 0,
			}, attempt, logPath)
			paramDraw = paramDraw + util.Opt(modelData, 'r0_search_offset', 10000)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['r0'],
			'{}/r0'.format(outPath), scratchDir, baseIndex, paramDraw=paramDraw, simDraw=paramDraw)
		r0 = process.GetR0(modelOutput)
		print(paramDraw, 'r0', r0, flush=True)
	attempt = WriteFilterLog({
		'filter' : 'r0',
		'value' : r0,
		'draw' : paramDraw,
		'success' : 1,
	}, attempt, logPath)
	return paramDraw, attempt


def RunUnmit(
		baseIndex, paramDraw, modelName, modelData, scratchDir,
		specPath, outPath, logPath, attempt=0):
	lower_pdr = util.Opt(modelData, 'minimum_pdr')
	upper_pdr = util.Opt(modelData, 'maximum_pdr')
	deathRate = False
	while deathRate is False or not util.InsideOptionalBound(deathRate, lower_pdr, upper_pdr):
		if deathRate is not False:
			attempt = WriteFilterLog({
				'filter' : 'deathRate',
				'value' : deathRate,
				'draw' : paramDraw,
				'success' : 0,
			}, attempt, logPath)
			paramDraw = paramDraw + util.Opt(modelData, 'r0_search_offset', 10000)
		paramDraw, attempt = RunR0(
			baseIndex, paramDraw, modelName, modelData, scratchDir,
			specPath, outPath, logPath, attempt=attempt)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['unmit'],
			'{}/unmit'.format(outPath), scratchDir, baseIndex, paramDraw=paramDraw, simDraw=paramDraw)
		deathRate = process.GetPopulationDeathRate(modelOutput)
		print(paramDraw, 'deathRate', deathRate, flush=True)
	attempt = WriteFilterLog({
		'filter' : 'deathRate',
		'value' : deathRate,
		'draw' : paramDraw,
		'success' : 1,
	}, attempt, logPath)
	return paramDraw, attempt


def GetSatisfactoryDrawIndex(modelName, modelData, baseIndex, paramDraw, scratchDir, specPath, outPath):
	logPath = '{}/filter/{}/filter_log_{}'.format(outPath, baseIndex, baseIndex)
	if util.Opt(modelData, ['specs', 'unmit']) is not False:
		paramDraw, _ = RunUnmit(
			baseIndex, paramDraw, modelName, modelData, scratchDir,
			specPath, outPath, logPath)
	elif util.Opt(modelData, ['specs', 'r0']) is not False:
		paramDraw, _ = RunR0(
			baseIndex, paramDraw, modelName, modelData, scratchDir,
			specPath, outPath, logPath)
	return paramDraw
