import tqdm
import numpy as np
import pandas as pd
import statsmodels.api as sm
import itertools
import subprocess
import os
import sys
import warnings

import source.include.utilities as util
import source.process as process

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_batch_limit_short'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
ignoreBroken = sys.argv[3] if len(sys.argv) > 3 else 'false'
resultsPath = '../../results/{}'.format(modelName)

#warnings.simplefilter("error")

percentiles = [0.025, 0.1, 0.33, 0.5, 0.67, 0.9, 0.975]
df = process.GetRunSummary(modelName, scratchDir, ignoreBroken == 'true')

util.OutputToFile(df, '{}/draws'.format(resultsPath))
util.OutputToFile(df.transpose().describe(percentiles).transpose(), '{}/stats'.format(resultsPath))
util.OutputToFile(df.transpose().describe([x/100 for x in range(1, 100)]), '{}/percentiles'.format(resultsPath))

util.CheckDf(df)
