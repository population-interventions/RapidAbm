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
import source.results_format as results_format

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_batch'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'
resultsPath = '../../results/{}'.format(modelName)

results_format.ProcessDrawFile(modelName, scratchDir, resultsPath)
