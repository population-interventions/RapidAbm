import tqdm
import itertools
import sys

import source.include.utilities as util
import source.abm as abm
import source.process as process

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_filter'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
baseIndex = int(sys.argv[3]) if len(sys.argv) > 3 else 424
batchSize = int(sys.argv[4]) if len(sys.argv) > 4 else 100

modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
specPath = modelData['specs']['specPath']
outPath = modelData['specs']['runOutPath']

index = baseIndex
if util.Opt(modelData, ['specs', 'r0']) is not False:
	modelOutput = abm.RunModelRaw(
		modelName, specPath, modelData['specs']['r0'],
		'{}/r0'.format(outPath), scratchDir, index)
	r0 = process.GetR0(modelOutput)
	
	while r0 < modelData['minimum_r0']:
		print(index, r0)
		index = index + util.Opt(modelData, 'r0_search_offset', 10000)
		modelOutput = abm.RunModelRaw(
			modelName, specPath, modelData['specs']['r0'],
			'{}/r0'.format(outPath), scratchDir, index)
		r0 = process.GetR0(modelOutput)
	print(index, r0)

util.WriteToFile("", '{}/filtered_runs/{}'.format(outPath, index))

if util.Opt(modelData, ['specs', 'unmit']) is not False:
	modelOutput = abm.RunModelRaw(
		modelName, specPath, modelData['specs']['unmit'],
		'{}/unmit'.format(outPath), scratchDir, index)

if util.Opt(modelData, ['specs', 'batch']):
	for spec in modelData['specs']['batch']:
		modelOutput = abm.RunModelRaw(
			modelName, specPath, spec,
			'{}/main/{}'.format(outPath, spec), scratchDir, index)
		