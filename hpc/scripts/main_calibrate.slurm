#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH -A punim1497
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="Calib"
#SBATCH --array=0

date '+%A %W %Y %X'
#module load GCCcore/11.3.0
#module load Rust/1.78.0
module load Anaconda3/2022.10

eval "$(conda shell.bash hook)"
conda activate /data/gpfs/projects/punim1497/env/defaultEnv
cd /data/gpfs/projects/punim1497/abm/rapidAbm/wrapper

python run_cal_r0.py $name $scratch
#python run_cal_r0.py r0_cal_small /data/scratch/projects/punim1497/abm

date '+%A %W %Y %X'

