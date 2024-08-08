import sys
import source.include.utilities as util

modelName    = sys.argv[1]
paramName    = sys.argv[2]
default      = sys.argv[3] if len(sys.argv) > 3 else '4'

modelData = util.LoadJson('../model_specs/{}'.format(modelName))
if (modelData is not False):
	print(util.Opt(modelData, ['hpcParams', paramName], default))
else:
	print(default)
