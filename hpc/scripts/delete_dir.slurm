#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH -A punim1497
#SBATCH --time 3:00:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="DeleteDir"
#SBATCH --array=0

date '+%A %W %Y %X'

echo "Deleting temp"
echo $name
echo $scratch
time $(find $scratch/${name}_temp -delete)

date '+%A %W %Y %X'
