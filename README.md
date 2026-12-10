An agent based model of infectious disease. This model is designed to evaluate the relative long-term effectiveness of pandemic responses, with components such as vaccinate rollout, social distancing, mask use, and lockdowns. The model is designed to run 6.6 million agents for three years, with a daily cycle, through a few dozen pathogen and policy scenarios.

This repository includes
- Models configured in /model_specs that draw data from /data.
- A Python wrapper in /wrapper that handles the calibration and execution of the model across multiple scenarios.
- A Rust-based agent based model in /src that can be passed to a model spec to run.
- Slurm HPC scripts for running batches of model runs in /hpc.

See docs/abmSpec.pdf for details.
