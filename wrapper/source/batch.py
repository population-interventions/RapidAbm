
import source.include.utilities as util

def GenerateModelSpecBatch(dimensions, baseSpec):
	defaultsList = util.FullCrossProduct(dimensions, dictValues=True)
	fullSpecs = []
	for specMod in defaultsList:
		spec = baseSpec
		for changes in specMod.values():
			spec = util.FillDefaults(changes, spec)
		fullSpecs.append(spec)
	return fullSpecs


def SetupBatch(modelName, scratchDir):
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))

	baseSpec = util.LoadJson('../model_specs/{}'.format(modelData['base_model']))
	fullSpecs = GenerateModelSpecBatch(modelData['dimensions'], baseSpec)
	
	pathList = []
	for index, spec in enumerate(fullSpecs):
		specPath = '{}/{}'.format(scratchDir, modelName)
		fullSpecPath = '{}/specs/main_{}'.format(specPath, index)
		print('Writing', fullSpecPath)
		util.WriteJsonFile(spec, fullSpecPath)
		pathList.append(fullSpecPath)
	
	modelData['batchPaths'] = pathList
	util.WriteJsonFile(modelData, '{}/{}/batch_config'.format(scratchDir, modelName))

