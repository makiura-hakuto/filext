use clap::{Command, CommandFactory};
use clap_complete::Shell;
use std::path::Path;

fn generate_impl(
    shell: Shell,
    app: &mut Command,
    appname: &str,
    outdir: &Path,
    file: String,
) {
    let destfile = outdir.join(file);

    std::fs::create_dir_all(destfile.parent().unwrap()).unwrap();

    if let Ok(mut dest) = std::fs::File::create(destfile) {
        clap_complete::generate(shell, app, appname, &mut dest);
    }
}

pub(crate) fn generate(outdir: &Path) {
    use clap_complete::Shell::{Bash, Elvish, Fish, PowerShell, Zsh};

    let appname = "filext";
    let mut app = crate::Args::command();
    app.set_bin_name(appname);

    generate_impl(
        Bash,
        &mut app,
        appname,
        outdir,
        format!("bash/{appname}"),
    );

    generate_impl(
        Elvish,
        &mut app,
        appname,
        outdir,
        format!("elvish/{appname}"),
    );

    generate_impl(
        Fish,
        &mut app,
        appname,
        outdir,
        format!("fish/{appname}.fish"),
    );

    generate_impl(
        PowerShell,
        &mut app,
        appname,
        outdir,
        format!("powershell/_{appname}.ps1"),
    );

    generate_impl(
        Zsh,
        &mut app,
        appname,
        outdir,
        format!("zsh/_{appname}"),
    );
}