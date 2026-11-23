import tqdm
import itertools
import sys
import math

import source.include.utilities as util
import source.abm as abm
import source.process as process
import source.indexFilter as indexFilter

modelName = sys.argv[1] if len(sys.argv) > 1 else 'tiny_batch'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
baseIndex = int(sys.argv[3]) if len(sys.argv) > 3 else 20

modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
specPath = modelData['specs']['specPath']
outPath = modelData['specs']['runOutPath']

if util.Opt(modelData, ['specs', 'batch']):
	print("CHECK MISSING")
	for i in range(baseIndex):
		for spec in modelData['specs']['batch']:
			path = '{}/main/{}'.format(outPath, spec)
			if not process.CheckRunOutput('{}/{}'.format(path, i)):
				print("missing", path, i)
