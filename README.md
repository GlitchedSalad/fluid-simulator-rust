# fluid_sim

A 2D particle-based fluid simulation in the terminal, written in Rust.
Inspired by Yusuke Endoh's fluid simulator from IOCCC 2012.

![Fluid simulation demo](assets/demo.gif)

## Features
- Smoothed Particle Hydrodynamics (SPH)
- Particle-based wall boundaries with friction
- ASCII rendering with marching squares

## Usage

Compile with cargo in release mode (the looping structure of the code makes debug build very slow). Then run the program with a pipe to a scene file. 

```sh
cargo build --release
./fluid_sim < scene.txt
```

If you run the program from cargo, pipe the file into the command.

```sh
cargo run --release < scene.txt
cat scene.txt | cargo run --release
```

Press Ctrl+C to quit.

### Scene Files

In scene files, any `#` is a wall, and any other non-whitespace character is fluid, and whitespace is empty. By default, scenes can be up to 100 columns by 40 rows, but maximum size can be adjusted by const variables in render.rs.

```
#                  #
#   abcacb         #
#   defdef         #
#                  #
####################
####################
```

### Simulation Adjustments

You can tweak the simulation const variables in physics.rs and the time-step in main.rs.

## Known issues
- Fluid can leak or spray through walls on hard impacts.
- When a small drip of liquid falls, it can spontanously launch from eachother.

## References
- Müller et al., [Particle-Based Fluid Simulation for Interactive Applications](https://matthias-research.github.io/pages/publications/sca03.pdf) (2003)
- Akinci et al., [Versatile Rigid-Fluid Coupling for Incompressible SPH](https://cg.informatik.uni-freiburg.de/publications/2012_SIGGRAPH_rigidFluidCoupling.pdf) (2012)