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
onlyMissing = sys.argv[4] if len(sys.argv) > 4 else '0'

onlyMissing = (onlyMissing == '1' or onlyMissing == 1)
print("Check Missing", onlyMissing)
if onlyMissing:
	needToRun = False
	for spec in modelData['specs']['batch']:
		path = '{}/main/{}'.format(outPath, spec)
		if not process.CheckRunOutput('{}/{}'.format(path, baseIndex)):
			print("Rerunning model", path, baseIndex)
			needToRun = True
	if not needToRun:
		print("No missing models")
		sys.exit(0)

modelData = util.LoadJson('{}/{}/batch_config'.format(scratchDir, modelName))
specPath = modelData['specs']['specPath']
outPath = modelData['specs']['runOutPath']
paramDraw = math.floor(baseIndex / util.Opt(modelData, 'param_batch_size', 1)) + 5000

paramDraw = indexFilter.GetSatisfactoryDrawIndex(
	modelName, modelData, baseIndex, paramDraw, scratchDir, specPath, outPath)
util.WriteToFile("", '{}/filtered_runs/{}'.format(outPath, baseIndex))

if util.Opt(modelData, ['specs', 'batch']):
	if onlyMissing:
		for i in range(3):
			for spec in modelData['specs']['batch']:
				path = '{}/main/{}'.format(outPath, spec)
				if not process.CheckRunOutput('{}/{}'.format(path, baseIndex)):
					print("Running Missing", path)
					modelOutput = abm.RunModelRaw(
						modelName, specPath, spec,
						path, scratchDir, baseIndex, paramDraw=paramDraw, simDraw=baseIndex)
	else:
		for spec in modelData['specs']['batch']:
			path = '{}/main/{}'.format(outPath, spec)
			modelOutput = abm.RunModelRaw(
				modelName, specPath, spec,
				path, scratchDir, baseIndex, paramDraw=paramDraw, simDraw=baseIndex)
