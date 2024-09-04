
import source.include.utilities as util
import source.spec_gen as spec_gen


def WriteSpecToPath(spec, path, name):
	print('Writing', name)
	util.WriteJsonFile(spec, '{}/{}'.format(path, name))
	return name


def GetBatchIndexMapping(dimensions, limitRuns):
	if dimensions is False:
		return False
	valuesList = util.FullCrossProduct({
		k : list(v.keys()) for k, v in dimensions.items()
	})
	indexList = util.FullCrossProduct({
		k : list(range(len(v.keys()))) for k, v in dimensions.items()
	})
	batchMap = {}
	for value, index in zip(valuesList, indexList):
		name = 'm'
		for v in index.values():
			name = name + str(v)
		batchMap[name] = value
	if limitRuns is not False:
		batchMap = {k : batchMap[k] for k in limitRuns}
	return batchMap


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
			spec = util.FillDefaults(changes, spec, processAppend=True)
		name = 'm'
		for v in index.values():
			name = name + str(v)
		fullSpecs[name] = spec
	
	if util.OptExists(modelData, 'limit_runs'):
		fullSpecs = {k : fullSpecs[k] for k in modelData['limit_runs']}
	pathList = []
	for name, spec in fullSpecs.items():
		pathList.append(WriteSpecToPath(spec, specPath, name))
	return pathList


def SetupBatch(modelName, scratchDir):
	modelData = util.LoadJson('../model_specs/wrapper/{}'.format(modelName))

	baseSpec = util.LoadJson('../model_specs/{}'.format(modelData['base_model']))
	specPath = '{}/{}/specs'.format(scratchDir, modelName)
	if util.OptExists(modelData, 'modifiers'):
		baseSpec = util.FillDefaults(util.Opt(modelData, 'modifiers'), baseSpec)
	
	r0_path = False
	unmit_path = False
	if not util.Opt(modelData, 'skip_r0'):
		r0_spec = spec_gen.CovertToR0Cal(baseSpec)
		r0_path = WriteSpecToPath(r0_spec, specPath, 'r0')
	if not util.Opt(modelData, 'skip_unmitigated'):
		unmit_spec = spec_gen.ConvertToUnmitigated(baseSpec)
		unmit_path = WriteSpecToPath(unmit_spec, specPath, 'unmit')
	
	baseModelType = util.Opt(modelData, 'base_batch_model')
	if baseModelType == 'r_0':
		baseSpec = spec_gen.CovertToR0Cal(baseSpec)
	elif baseModelType == 'r_eff':
		baseSpec = spec_gen.CovertToReffCal(baseSpec)
	elif baseModelType == 'unmitigated':
		baseSpec = spec_gen.CovertToR0Cal(baseSpec)
	elif baseModelType is not False:
		raise ValueError('Unknown base model type {}'.format(baseModelType))
	
	batchList = GenerateModelSpecBatch(modelData, specPath, baseSpec)
	modelData['specs'] = {
		'batch' : batchList,
		'r0' : r0_path,
		'unmit' : unmit_path,
		'specPath' : specPath,
		'runOutPath' : '{}/{}/raw'.format(scratchDir, modelName),
	}
	util.WriteJsonFile(modelData, '{}/{}/batch_config'.format(scratchDir, modelName))
