#!/bin/bash

glslc shaders/main.vert -o assets/main.vert.spv
glslc shaders/main.frag -o assets/main.frag.spv

slangc shaders/main.slang -DSOLID -o assets/gizmo.vert.spv
slangc shaders/main.slang -DSOLID -o assets/gizmo.frag.spv

slangc shaders/shadow.slang -entry vsMain -stage vertex -o assets/shadow.vert.spv
slangc shaders/shadow.slang -entry fsMain -stage fragment -o assets/shadow.frag.spv

slangc shaders/skybox.slang -entry vsMain -stage vertex -o assets/skybox.vert.spv
slangc shaders/skybox.slang -entry fsMain -stage fragment -o assets/skybox.frag.spv

slangc shaders/main2d.slang -entry vsMain -stage vertex  -o assets/main2d.vert.spv
slangc shaders/main2d.slang -entry fsMain -stage fragment -o assets/main2d.frag.spv

slangc shaders/text.slang -entry vsMain -stage vertex -o assets/text.vert.spv
slangc shaders/text.slang -entry fsMain -stage fragment -o assets/text.frag.spv


