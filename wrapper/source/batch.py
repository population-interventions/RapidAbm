
import source.include.utilities as util
import source.spec_gen as spec_gen


def WriteSpecToPath(spec, path, name):
	print('Writing', name)
	util.WriteJsonFile(spec, '{}/{}'.format(path, name))
	return name


def GenerateModelSpecBatch(modelData, specPath, baseSpec):
	if 'dimensions' not in modelData:
		return False
	dimensions = modelData['dimensions']
	defaultsList = util.FullCrossProduct(dimensions, dictValues=True)
	indexList = util.FullCrossProduct({
		k : list(range(len(v.keys()))) for k, v in dimensions.items()
	})
	fullSpecs = {}
	for specMod, index in zip(defaultsList, indexList):
		spec = baseSpec
		for changes in specMod.values():
			spec = util.FillDefaults(changes, spec)
		name = 'm'
		for v in index.values():
			name = name + str(v)
		fullSpecs[name] = spec
	
	pathList = []
	for name, spec in fullSpecs.items():
		pathList.append(WriteSpecToPath(spec, specPath, name))
	return pathList


def SetupBatch(modelName, scratchDir):
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))

	baseSpec = util.LoadJson('../model_specs/{}'.format(modelData['base_model']))
	specPath = '{}/{}/specs'.format(scratchDir, modelName)
	
	batchList = GenerateModelSpecBatch(modelData, specPath, baseSpec)
	
	modelData['specs'] = {
		'batch' : batchList,
		'r0' : WriteSpecToPath(spec_gen.CovertToR0Cal(baseSpec), specPath, 'r0'),
		'unmit' : WriteSpecToPath(spec_gen.CovertToR0Cal(baseSpec), specPath, 'unmit'),
		'specPath' : specPath,
		'runOutPath' : '{}/{}/raw'.format(scratchDir, modelName),
	}
	util.WriteJsonFile(modelData, '{}/{}/batch_config'.format(scratchDir, modelName))

