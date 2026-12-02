use crate::backend::{logged, PlatformLocations};

use anyhow::Context;

use crate::cli::{run_command, BindingBuilder, BindingBuilderSettings};

use std::path::PathBuf;
use std::process::Command;

pub(crate) struct DotnetBindingBuilder {
    settings: BindingBuilderSettings,
    platforms: PlatformLocations,
    extra_files: Vec<PathBuf>,
}

impl DotnetBindingBuilder {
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
        self.settings.destination_path.join("dotnet")
    }

    fn build_dir(&self) -> PathBuf {
        let mut output_dir = self.output_dir();
        output_dir.push(self.settings.library.settings.name.to_string());
        output_dir
    }
}

impl BindingBuilder for DotnetBindingBuilder {
    fn name() -> &'static str {
        "dotnet"
    }

    fn generate(&mut self, _is_packaging: bool, generate_doxygen: bool) -> anyhow::Result<()> {
        // Clear/create generated files
        let build_dir = self.build_dir();
        if build_dir.exists() {
            logged::remove_dir_all(&build_dir)
                .with_context(|| format!("failed to remove {}", build_dir.display()))?;
        }
        logged::create_dir_all(&build_dir)
            .with_context(|| format!("failed to create {}", build_dir.display()))?;

        let config = crate::backend::dotnet::DotnetBindgenConfig {
            output_dir: build_dir,
            ffi_name: self.settings.ffi_name,
            extra_files: self.extra_files.clone(),
            platforms: self.platforms.clone(),
            generate_doxygen,
        };

        crate::backend::dotnet::generate_dotnet_bindings(&self.settings.library, &config)
    }

    fn build(&mut self) -> anyhow::Result<()> {
        run_command(
            Command::new("dotnet")
                .current_dir(self.output_dir())
                .arg("build")
                .arg("--configuration")
                .arg("Release"),
        )
    }

    fn test(&mut self) -> anyhow::Result<()> {
        // Run unit tests
        run_command(
            Command::new("dotnet")
                .current_dir(self.output_dir())
                .arg("test")
                .arg("--configuration")
                .arg("Release"),
        )
    }

    fn package(&mut self) -> anyhow::Result<()> {
        // Produce a nupkg
        run_command(
            Command::new("dotnet")
                .current_dir(self.output_dir())
                .arg("pack")
                .arg("--configuration")
                .arg("Release")
                .arg("--include-symbols")
                .arg("--output")
                .arg("nupkg"),
        )
    }
}
