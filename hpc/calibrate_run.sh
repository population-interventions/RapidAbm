PROJECT=$(readlink -f .)
PROJECT=${PROJECT/'/data/gpfs/projects/'/''}
PROJECT="${PROJECT%%/*}"

BASE_FOLDER=/data/gpfs/projects/$PROJECT/abm/rapidAbm/hpc/scripts
cd $BASE_FOLDER

name=$(echo ${1:-calibration})

scratch=/data/scratch/projects/$PROJECT/abm
scriptDir=/data/gpfs/projects/$PROJECT/abm/slurm_out/$name
mkdir -p $scriptDir/

echo $name

# Runs calibration file
# Argument 1: Model name

#mv ${scratch}/${name}${mod} ${scratch}/${name}${mod}_temp
#PRE=$(sbatch --export=name=$name --mail-user=$EMAIL --account=$PROJECT --mail-type=END delete_dir.slurm)
#echo $PRE
#SUB_PRE=$(echo ${PRE##* })

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd /data/gpfs/projects/$PROJECT/abm/rapidAbm/wrapper
hpcMem=$(python readWrapperParamForBash.py $name hpc_memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name hpc_time 1:00:00)

cd $scriptDir

BUILD=$(sbatch --export=name=$name,scratch=$scratch --time=4:00 --account=$PROJECT --array=0 $BASE_FOLDER/build_model.slurm)
echo $BUILD
SUB_BUILD=$(echo ${BUILD##* })

MAIN=$(sbatch --export=name=$name,scratch=$scratch --account=$PROJECT --account=$PROJECT --array=0 --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem $BASE_FOLDER/main_calibrate.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })

sleep 3
squeue --me
