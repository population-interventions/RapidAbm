
import copy
import math
import source.include.utilities as util

def CovertToR0Cal(spec):
	spec = copy.deepcopy(spec)
	
	spec['calibration'] = {
		"only_initial_cases_infect" : True,
		"end_after_initial_cases" : True
	}
	spec['global_params']['incursion_mult'] = 0
	spec['init_params']['infections'] = math.floor(spec['agent_params']['agent_count'] / 100)
	if spec['init_params']['infections'] < 1:
		spec['init_params']['infections'] = 1
	spec['vaccine_params']['disable_component'] = True
	spec['policy_params']['max_stage'] = 0
	spec['contact_tracing']['notice_chance_mult'] = 0
	spec['contact_tracing']['disable_contact_tracing'] = True
	spec['output']['output_init_vaccine'] = False
	return spec


def CovertToReffCal(spec):
	spec = copy.deepcopy(spec)
	
	spec['calibration'] = {
		"only_initial_cases_infect" : True,
		"end_after_initial_cases" : True
	}
	spec['sim_days'] = 100
	spec['global_params']['incursion_mult'] = 0
	spec['init_params']['infections'] = math.floor(spec['agent_params']['agent_count'] / 100)
	spec['contact_tracing']['notice_chance_mult'] = 0
	spec['contact_tracing']['disable_contact_tracing'] = True
	spec['output']['output_init_vaccine'] = False
	return spec


def ConvertToUnmitigated(spec):
	spec = copy.deepcopy(spec)
	
	spec['calibration'] = {
		"end_on_zero_cases" : True
	}
	spec['sim_days'] = 365
	spec['global_params']['incursion_mult'] = 0
	spec['vaccine_params']['disable_component'] = True
	spec['policy_params']['max_stage'] = 0
	spec['contact_tracing']['notice_chance_mult'] = 0
	spec['contact_tracing']['disable_contact_tracing'] = True
	spec['output']['output_init_vaccine'] = False
	return spec
