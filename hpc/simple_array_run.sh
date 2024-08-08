
BASE_FOLDER='/data/gpfs/projects/punim1497/abm/rapidAbm/hpc/scripts'
cd $BASE_FOLDER

name=$(echo ${1:-calibration})
let "runs = ${2:-100} - 1"

#scratch="/data/gpfs/projects/punim1497/pmslt/scratch"
scratch="/data/scratch/projects/punim1497/abm"
scriptDir=/data/gpfs/projects/punim1497/abm/slurm_out/$name
mkdir -p scriptDir/

echo $name
echo $runs

# Runs calibration file
# Argument 1: Model name
# Argument 2: The number of simulations to run.

#mv ${scratch}/${name}${mod} ${scratch}/${name}${mod}_temp
#PRE=$(sbatch --export=name=$name --mail-user=$EMAIL --mail-type=END delete_dir.slurm)
#echo $PRE
#SUB_PRE=$(echo ${PRE##* })

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd '/data/gpfs/projects/punim1497/abm/rapidAbm/wrapper'
hpcMem=$(python readParamForBash.py $name hpc_memory 4000)
hpcTime=$(python readParamForBash.py $name hpc_time 1:00:00)

cd $BASE_FOLDER

BUILD=$(sbatch --export=name=$name --output=$scriptDir/slurm-%j-build.out --time=4:00 --array=0 build_model.slurm)
echo $BUILD
SUB_BUILD=$(echo ${BUILD##* })

MAIN=$(sbatch --export=name=$name --output=$scriptDir/slurm-array-%A_%a.out --array=0-$runs --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem main_run_array.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })

sleep 3
squeue --me
