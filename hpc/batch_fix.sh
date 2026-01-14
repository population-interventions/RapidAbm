PROJECT=$(readlink -f .)
PROJECT=${PROJECT/'/data/gpfs/projects/'/''}
PROJECT="${PROJECT%%/*}"

BASE_FOLDER=/data/gpfs/projects/$PROJECT/abm/rapidAbm/hpc/scripts
cd $BASE_FOLDER

name=$(echo ${1:-calibration})

scratch=/data/scratch/projects/$PROJECT/abm
scriptDir=/data/gpfs/projects/$PROJECT/abm/slurm_out/$name

echo $name
echo $2

# Runs calibration file
# Argument 1: Model name
# Argument 2: Array specification (eg 3-6 or 124,56,23)


module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd /data/gpfs/projects/$PROJECT/abm/rapidAbm/wrapper
hpcMem=$(python readWrapperParamForBash.py $name hpc_memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name hpc_time 0:10:00)
hpcTimePost=$(python readWrapperParamForBash.py $name hpc_time_post 0:10:00)

cd $scriptDir

# The second variable is empty if we just want to reaggregate the output, without running any jobs.
if [ -z $2 ]; then
	POST=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --time=$hpcTimePost $BASE_FOLDER/batch_post.slurm)
	echo $POST
	SUB_POST=$(echo ${POST##* })
else
	MAIN=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --array=$2 --time=$hpcTime --mem-per-cpu=$hpcMem $BASE_FOLDER/batch_array.slurm)
	echo $MAIN
	SUB_MAIN=$(echo ${MAIN##* })

	POST=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --time=$hpcTimePost --dependency=afterok:$SUB_MAIN $BASE_FOLDER/batch_post.slurm)
	echo $POST
	SUB_POST=$(echo ${POST##* })
fi
