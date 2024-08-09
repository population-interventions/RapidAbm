import os
import subprocess
import numpy as np
import pandas as pd

import source.include.utilities as util

def RunModel(modelName, specName, scratchDir, index):
	if os.name == 'nt':
		binPath = '../target/release/rapid_abm.exe'
		specPath = 'model_specs'
	else:
		binPath = '{}/build/{}/release/rapid_abm'.format(scratchDir, modelName)
		specPath = '{}/{}'.format(scratchDir, modelName)
	outputPath = '{}/{}/{}'.format(scratchDir, modelName, specName)
	
	exitCode = subprocess.check_call([binPath, specName, str(index), outputPath, specPath], cwd='..')
	indexOutput = '{}/{}'.format(outputPath, index)
	return indexOutput
	