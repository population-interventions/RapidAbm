
import source.include.utilities as util
import source.abm as abm
import source.process as process


def RunR0(index, modelName, modelData, scratchDir, specPath, outPath):
	lower_r0 = util.Opt(modelData, 'minimum_r0')
	upper_r0 = util.Opt(modelData, 'maximum_r0')
	r0 = False
	while r0 is False or not util.InsideOptionalBound(r0, lower_r0, upper_r0):
		if r0 is not False:
			index = index + util.Opt(modelData, 'r0_search_offset', 10000)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['r0'],
			'{}/r0'.format(outPath), scratchDir, index)
		r0 = process.GetR0(modelOutput)
		print(index, 'r0', r0, flush=True)
	return index


def RunUnmit(index, modelName, modelData, scratchDir, specPath, outPath):
	lower_pdr = util.Opt(modelData, 'minimum_pdr')
	upper_pdr = util.Opt(modelData, 'maximum_pdr')
	deathRate = False
	while deathRate is False or not util.InsideOptionalBound(deathRate, lower_pdr, upper_pdr):
		if deathRate is not False:
			index = index + util.Opt(modelData, 'r0_search_offset', 10000)
		index = RunR0(index, modelName, modelData, scratchDir, specPath, outPath)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['unmit'],
			'{}/unmit'.format(outPath), scratchDir, index)
		deathRate = process.GetPopulationDeathRate(modelOutput)
		print(index, 'deathRate', deathRate, flush=True)
	return index


def GetSatisfactoryDrawIndex(modelName, modelData, baseIndex, scratchDir, specPath, outPath):
	index = baseIndex
	if util.Opt(modelData, ['specs', 'unmit']) is not False:
		index = RunUnmit(index, modelName, modelData, scratchDir, specPath, outPath)
	elif util.Opt(modelData, ['specs', 'r0']) is not False:
		index = RunR0(index, modelName, modelData, scratchDir, specPath, outPath)
	return index
