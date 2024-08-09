#!/bin/bash
#SBATCH --partition cascade
#SBATCH -A punim1497
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="Filter"
#SBATCH --array=0

date '+%A %W %Y %X'
#module load GCCcore/11.3.0
#module load Rust/1.78.0
module load Anaconda3/2022.10

eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv
cd /data/gpfs/projects/punim1497/abm/rapidAbm/wrapper

python run_r0_filter.py $name $scratch ${SLURM_ARRAY_TASK_ID} $offset

date '+%A %W %Y %X'

