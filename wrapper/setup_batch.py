import tqdm
import itertools
import sys

import source.include.utilities as util
import source.abm as abm
import source.process as process

modelName = sys.argv[1] if len(sys.argv) > 1 else 'small_filter'
scratchDir = sys.argv[2] if len(sys.argv) > 2 else 'C:/Dev/Repos/ABM/scratch'


modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))