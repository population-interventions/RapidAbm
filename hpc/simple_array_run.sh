PROJECT=$(readlink -f .)
PROJECT=${PROJECT/'/data/gpfs/projects/'/''}
PROJECT="${PROJECT%%/*}"

BASE_FOLDER=/data/gpfs/projects/$PROJECT/abm/rapidAbm/hpc/scripts
cd $BASE_FOLDER

name=$(echo ${1:-calibration})
let "runs = ${2:-100} - 1"

scratch=/data/scratch/projects/$PROJECT/abm
scriptDir=/data/gpfs/projects/$PROJECT/abm/slurm_out/$name
mkdir -p $scriptDir/
mkdir -p $scratch/$name/

echo $name
echo $runs

# Runs calibration file
# Argument 1: Model name
# Argument 2: The number of simulations to run.

# Delete old data
mv ${scratch}/${name} ${scratch}/${name}_temp
PRE=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT delete_dir.slurm)
echo $PRE
SUB_PRE=$(echo ${PRE##* })

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd /data/gpfs/projects/$PROJECT/abm/rapidAbm/wrapper
hpcMem=$(python readParamForBash.py $name memory 40000)
hpcTime=$(python readParamForBash.py $name time 60:00:00)

cd $scriptDir

BUILD=$(sbatch --export=name=$name,scratch=$scratch --time=4:00 --account=$PROJECT --array=0 $BASE_FOLDER/build_model.slurm)
echo $BUILD
SUB_BUILD=$(echo ${BUILD##* })

MAIN=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --array=0-$runs --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem $BASE_FOLDER/main_run_array.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })
echo $SUB_MAIN
