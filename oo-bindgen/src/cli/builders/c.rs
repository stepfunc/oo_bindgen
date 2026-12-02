use crate::backend::PlatformLocations;

use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;

use crate::cli::{run_command, BindingBuilder, BindingBuilderSettings};

pub(crate) struct CBindingBuilder {
    settings: BindingBuilderSettings,
    platforms: PlatformLocations,
    extra_files: Vec<PathBuf>,
}

impl CBindingBuilder {
    pub(crate) fn new(
        settings: BindingBuilderSettings,
        platforms: PlatformLocations,
        extra_files: &[PathBuf],
    ) -> Self {
        Self {
            settings,
            platforms,
            extra_files: extra_files.to_vec(),
        }
    }

    fn output_dir(&self) -> PathBuf {
        self.settings.destination_path.join("c/generated")
    }

    fn build_dir(&self) -> PathBuf {
        self.settings.destination_path.join("c/build")
    }
}

impl BindingBuilder for CBindingBuilder {
    fn name() -> &'static str {
        "c"
    }

    fn generate(&mut self, _is_packaging: bool, generate_doxygen: bool) -> anyhow::Result<()> {
        let config = crate::backend::c::CBindgenConfig {
            output_dir: self.output_dir(),
            ffi_name: self.settings.ffi_name,
            extra_files: self.extra_files.clone(),
            platform_locations: self.platforms.clone(),
            generate_doxygen,
        };

        crate::backend::c::generate_c_package(&self.settings.library, &config)
    }

    fn build(&mut self) -> anyhow::Result<()> {
        // Clear/create build directory
        let build_dir = self.build_dir();
        if build_dir.exists() {
            std::fs::remove_dir_all(&build_dir)
                .with_context(|| format!("failed to remove {}", build_dir.display()))?;
        }
        std::fs::create_dir_all(&build_dir)
            .with_context(|| format!("failed to create {}", build_dir.display()))?;

        // CMake configure
        run_command(Command::new("cmake").current_dir(&build_dir).arg(".."))?;

        // CMake build
        run_command(
            Command::new("cmake")
                .current_dir(&build_dir)
                .args(["--build", ".", "--config", "Debug"]),
        )
    }

    fn test(&mut self) -> anyhow::Result<()> {
        // Run unit tests
        run_command(
            Command::new("ctest")
                .current_dir(self.build_dir())
                .args([".", "-C", "Debug"]),
        )
    }

    fn package(&mut self) -> anyhow::Result<()> {
        // Already done in generate
        Ok(())
    }
}
