import os
import subprocess
import numpy as np
import pandas as pd

import source.include.utilities as util

def RunModel(modelName, specName, scratchDir, index, copiedSpec=False):
	if os.name == 'nt':
		binPath = '../target/release/rapid_abm.exe'
	else:
		binPath = '{}/build/{}/release/rapid_abm'.format(scratchDir, modelName)
		
	if copiedSpec:
		specPath = '{}/{}'.format(scratchDir, modelName)
	else:
		specPath = 'model_specs'
		
	outputPath = '{}/{}/{}'.format(scratchDir, modelName, specName)
	
	exitCode = subprocess.check_call([binPath, specName, str(index), outputPath, specPath], cwd='..')
	indexOutput = '{}/{}'.format(outputPath, index)
	return indexOutput


def RunModelRaw(modelName, specPath, specName, outputPath, scratchDir, index, paramDraw=False, simDraw=False):
	if os.name == 'nt':
		binPath = '../target/release/rapid_abm.exe'
	else:
		binPath = '{}/build/{}/release/rapid_abm'.format(scratchDir, modelName)
	if paramDraw is False:
		paramDraw = index
	if simDraw is False:
		simDraw = paramDraw
	args = [
		binPath, specName, str(index), outputPath,
		specPath, str(paramDraw), str(simDraw)]
	print("args", args)
	exitCode = subprocess.check_call(args, cwd='..')
	indexOutput = '{}/{}'.format(outputPath, index)
	return indexOutput
