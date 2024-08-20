import tqdm
import itertools
import sys

import source.include.utilities as util
import source.abm as abm
import source.process as process

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_batch'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
baseIndex = int(sys.argv[3]) if len(sys.argv) > 3 else 8
batchSize = int(sys.argv[4]) if len(sys.argv) > 4 else 100


modelData = util.LoadJson('{}/{}/batch_spec'.format(scratchDir, modelName))

index = baseIndex
modelOutput = abm.RunModel(modelName, modelData['r0_model'], scratchDir, index)
r0 = process.GetR0(modelOutput)

while r0 < modelData['minimum_r0']:
	print(index, r0)
	index = index + util.Opt(modelData, 'r0_search_offset', 10000)
	modelOutput = abm.RunModel(modelName, modelData['r0_model'], scratchDir, index)
	r0 = process.GetR0(modelOutput)

print(index, r0)
modelOutput = abm.RunModel(modelName, modelData['unmit_model'], scratchDir, index)
