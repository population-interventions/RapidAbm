
BASE_FOLDER='/data/gpfs/projects/punim1497/abm/rapidAbm/hpc/scripts'
cd $BASE_FOLDER

name=$(echo ${1:-calibration})

scratch="/data/scratch/projects/punim1497/abm"
scriptDir=/data/gpfs/projects/punim1497/abm/slurm_out/$name

echo $name
echo $2

# Runs calibration file
# Argument 1: Model name
# Argument 2: Array specification (eg 3-6 or 124,56,23)


module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd '/data/gpfs/projects/punim1497/abm/rapidAbm/wrapper'
hpcMem=$(python readWrapperParamForBash.py $name memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name time 0:10:00)
hpcTimePost=$(python readWrapperParamForBash.py $name time_post 0:10:00)

cd $scriptDir

if [ -z $2 ]; then
	$2=none
fi

# The second variable is empty if we just want to reaggregate the output, without running any jobs.
if [ "$2" == "none" ]; then
	MAIN=$(sbatch --export=name=$name,scratch=$scratch --array=$2 --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem $BASE_FOLDER/batch_array.slurm)
	echo $MAIN
	SUB_MAIN=$(echo ${MAIN##* })

	POST=$(sbatch --export=name=$name,scratch=$scratch --time=$hpcTimePost --dependency=afterok:$SUB_MAIN $BASE_FOLDER/batch_post.slurm)
	echo $POST
	SUB_POST=$(echo ${POST##* })
else
	POST=$(sbatch --export=name=$name,scratch=$scratch --time=$hpcTimePost $BASE_FOLDER/batch_post.slurm)
	echo $POST
	SUB_POST=$(echo ${POST##* })
fi
