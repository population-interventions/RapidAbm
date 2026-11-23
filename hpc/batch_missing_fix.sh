PROJECT=$(readlink -f .)
PROJECT=${PROJECT/'/data/gpfs/projects/'/''}
PROJECT="${PROJECT%%/*}"

BASE_FOLDER=/data/gpfs/projects/$PROJECT/abm/rapidAbm/hpc/scripts
cd $BASE_FOLDER

name=$(echo ${1:-calibration})
let "runs = ${2:-100} - 1"

scratch=/data/scratch/projects/$PROJECT/abm
scriptDir=/data/gpfs/projects/$PROJECT/abm/slurm_out/$name

echo $name
echo $runs

# Runs batch on the missing files
# Argument 1: Model name
# Argument 2: Draw count

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd /data/gpfs/projects/$PROJECT/abm/rapidAbm/wrapper
hpcMem=$(python readWrapperParamForBash.py $name hpc_memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name hpc_time 0:10:00)
hpcTimePost=$(python readWrapperParamForBash.py $name hpc_time_post 0:10:00)

cd $scriptDir

MAIN=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --array=0-$runs --time=$hpcTime --mem-per-cpu=$hpcMem $BASE_FOLDER/batch_array_missing.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })

POST=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --time=$hpcTimePost --dependency=afterok:$SUB_MAIN $BASE_FOLDER/batch_post.slurm)
echo $POST
SUB_POST=$(echo ${POST##* })
