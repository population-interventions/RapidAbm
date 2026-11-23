#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="Filter"
#SBATCH --array=0

date '+%A %W %Y %X'
#module load GCCcore/11.3.0
#module load Rust/1.87.0
module load Anaconda3/2022.10

eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv
cd /data/gpfs/projects/$SLURM_JOB_ACCOUNT/abm/rapidAbm/wrapper

python run_batch.py $name $scratch ${SLURM_ARRAY_TASK_ID} "1"

date '+%A %W %Y %X'

