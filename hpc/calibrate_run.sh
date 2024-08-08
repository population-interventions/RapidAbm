
BASE_FOLDER='/data/gpfs/projects/punim1497/abm/rapidAbm/hpc/scripts'
cd $BASE_FOLDER

name=$(echo ${1:-calibration})

#scratch="/data/gpfs/projects/punim1497/pmslt/scratch"
scratch="/data/scratch/projects/punim1497/abm"
scriptDir=/data/gpfs/projects/punim1497/abm/slurm_out/$name
mkdir -p scriptDir/

echo $name

# Runs calibration file
# Argument 1: Model name

#mv ${scratch}/${name}${mod} ${scratch}/${name}${mod}_temp
#PRE=$(sbatch --export=name=$name --mail-user=$EMAIL --mail-type=END delete_dir.slurm)
#echo $PRE
#SUB_PRE=$(echo ${PRE##* })

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd '/data/gpfs/projects/punim1497/abm/rapidAbm/wrapper'
hpcMem=$(python readWrapperParamForBash.py $name hpc_memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name hpc_time 1:00:00)

cd $BASE_FOLDER

BUILD=$(sbatch --export=name=$name,scratch=$scratch --output=$scriptDir/slurm-%j-build.out --time=4:00 --array=0 build_model.slurm)
echo $BUILD
SUB_BUILD=$(echo ${BUILD##* })

MAIN=$(sbatch --export=name=$name,scratch=$scratch --output=$scriptDir/slurm-%j-calibrate.out --array=0 --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem main_calibrate.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })

sleep 3
squeue --me
