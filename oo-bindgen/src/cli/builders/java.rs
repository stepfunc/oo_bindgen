use crate::backend::{logged, PlatformLocations};
use crate::cli::{run_command, BindingBuilder, BindingBuilderSettings};

use anyhow::Context;

use std::path::PathBuf;
use std::process::Command;

pub(crate) struct JavaBindingBuilder {
    settings: BindingBuilderSettings,
    platforms: PlatformLocations,
    extra_files: Vec<PathBuf>,
}

impl JavaBindingBuilder {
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
        self.settings.destination_path.join("java")
    }

    fn java_build_dir(&self) -> PathBuf {
        let mut output_dir = self.output_dir();
        output_dir.push(self.settings.library.settings.name.to_string());
        output_dir
    }

    fn maven(&self) -> Command {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("cmd");
            command.args(["/c", "mvn.cmd"]);
            command
        } else {
            Command::new("mvn")
        };

        command.current_dir(self.output_dir());
        command.arg("-B"); // No progress on CI

        command
    }
}

impl BindingBuilder for JavaBindingBuilder {
    fn name() -> &'static str {
        "java"
    }

    fn generate(&mut self, _is_packaging: bool, _generate_doxygen: bool) -> anyhow::Result<()> {
        let config = crate::backend::java::api::JavaBindgenConfig {
            java_output_dir: self.java_build_dir(),
            ffi_name: self.settings.ffi_name,
            group_id: self.settings.java_group_id.to_owned(),
            extra_files: self.extra_files.clone(),
            platforms: self.platforms.clone(),
        };

        // Clear/create Java generated files
        let build_dir = self.java_build_dir();
        if build_dir.exists() {
            logged::remove_dir_all(&build_dir)
                .with_context(|| format!("failed to remove {}", build_dir.display()))?;
        }
        logged::create_dir_all(&build_dir)
            .with_context(|| format!("failed to create {}", build_dir.display()))?;

        // Generate the Java code
        crate::backend::java::api::generate_java_bindings(&self.settings.library, &config)
    }

    fn build(&mut self) -> anyhow::Result<()> {
        run_command(self.maven().arg("compile"))
    }

    fn test(&mut self) -> anyhow::Result<()> {
        run_command(self.maven().arg("verify"))
    }

    fn package(&mut self) -> anyhow::Result<()> {
        run_command(self.maven().arg("package").arg("-DskipTests"))
    }
}
