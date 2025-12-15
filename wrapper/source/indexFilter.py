
import source.include.utilities as util
import source.abm as abm
import source.process as process

def RunR0(baseIndex, paramDraw, modelName, modelData, scratchDir, specPath, outPath):
	lower_r0 = util.Opt(modelData, 'minimum_r0')
	upper_r0 = util.Opt(modelData, 'maximum_r0')
	r0 = False
	while r0 is False or not util.InsideOptionalBound(r0, lower_r0, upper_r0):
		if r0 is not False:
			paramDraw = paramDraw + util.Opt(modelData, 'r0_search_offset', 10000)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['r0'],
			'{}/r0'.format(outPath), scratchDir, baseIndex, paramDraw=paramDraw, simDraw=paramDraw)
		r0 = process.GetR0(modelOutput)
		print(paramDraw, 'r0', r0, flush=True)
	return paramDraw


def RunUnmit(baseIndex, paramDraw, modelName, modelData, scratchDir, specPath, outPath):
	lower_pdr = util.Opt(modelData, 'minimum_pdr')
	upper_pdr = util.Opt(modelData, 'maximum_pdr')
	deathRate = False
	while deathRate is False or not util.InsideOptionalBound(deathRate, lower_pdr, upper_pdr):
		if deathRate is not False:
			paramDraw = paramDraw + util.Opt(modelData, 'r0_search_offset', 10000)
		paramDraw = RunR0(baseIndex, paramDraw, modelName, modelData, scratchDir, specPath, outPath)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['unmit'],
			'{}/unmit'.format(outPath), scratchDir, baseIndex, paramDraw=paramDraw, simDraw=paramDraw)
		deathRate = process.GetPopulationDeathRate(modelOutput)
		print(paramDraw, 'deathRate', deathRate, flush=True)
	return paramDraw


def GetSatisfactoryDrawIndex(modelName, modelData, baseIndex, paramDraw, scratchDir, specPath, outPath):
	if util.Opt(modelData, ['specs', 'unmit']) is not False:
		paramDraw = RunUnmit(baseIndex, paramDraw, modelName, modelData, scratchDir, specPath, outPath)
	elif util.Opt(modelData, ['specs', 'r0']) is not False:
		paramDraw = RunR0(baseIndex, paramDraw, modelName, modelData, scratchDir, specPath, outPath)
	return paramDraw
