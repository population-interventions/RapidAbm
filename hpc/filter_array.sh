
BASE_FOLDER='/data/gpfs/projects/punim1497/abm/rapidAbm/hpc/scripts'
cd $BASE_FOLDER

name=$(echo ${1:-calibration})
let "runs = ${2:-100} - 1"
let "offset = ${2:-100}"

scratch="/data/scratch/projects/punim1497/abm"
#scratch="/data/gpfs/projects/punim1497/abm/rapidAbm/output"
scriptDir=/data/gpfs/projects/punim1497/abm/slurm_out/$name
mkdir -p scriptDir/
mkdir -p scratch/$name/

echo $name
echo $runs

# Runs calibration file
# Argument 1: Model name
# Argument 2: The number of simulations to run.

# Delete old data
mv ${scratch}/${name} ${scratch}/${name}_temp
PRE=$(sbatch --export=name=$name,scratch=$scratch delete_dir.slurm)
echo $PRE
SUB_PRE=$(echo ${PRE##* })

module load Anaconda3/2022.10
eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv

cd '/data/gpfs/projects/punim1497/abm/rapidAbm/wrapper'
hpcMem=$(python readWrapperParamForBash.py $name memory 4000)
hpcTime=$(python readWrapperParamForBash.py $name time 0:10:00)

cd $BASE_FOLDER

BUILD=$(sbatch --export=name=$name,scratch=$scratch --output=$scriptDir/slurm-%A-build.out --time=4:00 --array=0 build_model.slurm)
echo $BUILD
SUB_BUILD=$(echo ${BUILD##* })

MAIN=$(sbatch --export=name=$name,scratch=$scratch,offset=$offset --output=$scriptDir/slurm-%A_%a-array.out --array=0-$runs --dependency=afterok:$SUB_BUILD --time=$hpcTime --mem-per-cpu=$hpcMem main_run_filter.slurm)
echo $MAIN
SUB_MAIN=$(echo ${MAIN##* })

POST=$(sbatch --export=name=$name,scratch=$scratch --output=$scriptDir/slurm-%A-post.out --time=5:00 --array=0 --dependency=afterok:$SUB_MAIN post_stats.slurm)
echo $POST
SUB_POST=$(echo ${POST##* })

