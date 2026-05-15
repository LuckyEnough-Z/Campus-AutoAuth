use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "CampusAutoAuth";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// 同步开机自启动状态到 HKCU\Run 注册表项（用户级，无需 UAC）
pub fn set_autostart(enable: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("reg");
        cmd.creation_flags(CREATE_NO_WINDOW);

        if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("获取程序路径失败: {}", e))?;
            let value = format!("\"{}\"", exe.to_string_lossy());
            cmd.args([
                "add", RUN_KEY, "/v", APP_NAME, "/t", "REG_SZ", "/d", &value, "/f",
            ]);
            let status = cmd
                .status()
                .map_err(|e| format!("调用 reg.exe 失败: {}", e))?;
            if !status.success() {
                return Err(format!("注册开机自启动失败: exit {:?}", status.code()));
            }
        } else {
            cmd.args(["delete", RUN_KEY, "/v", APP_NAME, "/f"]);
            // 删除时 key 不存在也会返回非 0，这里不视为错误
            let _ = cmd.status();
        }
    }

    #[cfg(not(windows))]
    {
        let _ = enable;
    }

    Ok(())
}

/// 查询当前是否已注册开机自启动
pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("reg");
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.args(["query", RUN_KEY, "/v", APP_NAME]);
        if let Ok(output) = cmd.output() {
            return output.status.success();
        }
        return false;
    }
    #[cfg(not(windows))]
    {
        false
    }
}
