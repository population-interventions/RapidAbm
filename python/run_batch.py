
import tqdm
import numpy as np
import pandas as pd
import itertools
import subprocess
import os

import source.include.utilities as util

result = subprocess.check_call(['../target/debug/rapid_abm.exe', 'small_model'], cwd='..')

print(result)
