SRC_DIR := shaders
BUILD_DIR := assets

SLANGC := slangc
GLSLC := glslc

VS_FLAGS := -entry vsMain -stage vertex
FS_FLAGS := -entry fsMain -stage fragment

OUTPUTS := \
	$(BUILD_DIR)/skybox.vert.spv \
	$(BUILD_DIR)/skybox.frag.spv \
	$(BUILD_DIR)/main2d.vert.spv \
	$(BUILD_DIR)/main2d.frag.spv \
	$(BUILD_DIR)/shadow.vert.spv \
	$(BUILD_DIR)/shadow.frag.spv \
	$(BUILD_DIR)/text.vert.spv \
	$(BUILD_DIR)/text.frag.spv \
	$(BUILD_DIR)/main.vert.spv \
	$(BUILD_DIR)/main.frag.spv \
	$(BUILD_DIR)/gizmo.vert.spv \
	$(BUILD_DIR)/gizmo.frag.spv 

.PHONY: clean all

all: $(OUTPUTS)

$(BUILD_DIR)/main.vert.spv: $(SRC_DIR)/main.slang
	$(SLANGC) $(VS_FLAGS) $< -o $@

$(BUILD_DIR)/main.frag.spv: $(SRC_DIR)/main.slang
	$(SLANGC) $(FS_FLAGS) $< -o $@

$(BUILD_DIR)/gizmo.vert.spv: $(SRC_DIR)/main.slang
	$(SLANGC) $(VS_FLAGS) -DSOLID $< -o $@

$(BUILD_DIR)/gizmo.frag.spv: $(SRC_DIR)/main.slang
	$(SLANGC) $(FS_FLAGS) $< -DSOLID -o $@

$(BUILD_DIR)/%.vert.spv: $(SRC_DIR)/%.slang
	$(SLANGC) $< $(VS_FLAGS) -o $@

$(BUILD_DIR)/%.frag.spv: $(SRC_DIR)/%.slang
	$(SLANGC) $< $(FS_FLAGS) -o $@


clean:
	rm assets/*.spv

