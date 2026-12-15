//! Seletor nativo de ficheiros (PDF) com o diálogo moderno do Windows.
//!
//! Usa o **Common Item Dialog** (`IFileOpenDialog`) em vez da API legada
//! `GetOpenFileNameW` (comdlg32): o diálogo antigo carrega a vista shell
//! clássica e causava crashes (`0xc0000005`) com extensões shell modernas e
//! DPI awareness `PerMonitorV2`. O Common Item Dialog é o recomendado desde o
//! Windows Vista e é estável em ecrãs de DPI alto.

use std::path::{Path, PathBuf};

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IBindCtx,
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName,
        FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, SIGDN_FILESYSPATH,
    };

    pub fn pick_pdf(current: Option<&Path>) -> Option<PathBuf> {
        // O diálogo usa COM: inicializa STA nesta thread. Se já estiver
        // inicializada noutro modelo, `RPC_E_CHANGED_MODE` não é fatal — o
        // diálogo continua a funcionar e não fazemos `CoUninitialize`.
        let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let initialized = init.is_ok();
        let picked = unsafe { pick_inner(current) };
        if initialized {
            unsafe { CoUninitialize() };
        }
        picked
    }

    unsafe fn pick_inner(current: Option<&Path>) -> Option<PathBuf> {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;

        if let Ok(options) = dialog.GetOptions() {
            let _ = dialog
                .SetOptions(options | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST);
        }

        let title = HSTRING::from("Escolher currículo (PDF)");
        let _ = dialog.SetTitle(&title);

        let pdf_name = HSTRING::from("Documentos PDF (*.pdf)");
        let pdf_spec = HSTRING::from("*.pdf");
        let all_name = HSTRING::from("Todos os ficheiros (*.*)");
        let all_spec = HSTRING::from("*.*");
        let filters = [
            COMDLG_FILTERSPEC {
                pszName: PCWSTR(pdf_name.as_ptr()),
                pszSpec: PCWSTR(pdf_spec.as_ptr()),
            },
            COMDLG_FILTERSPEC {
                pszName: PCWSTR(all_name.as_ptr()),
                pszSpec: PCWSTR(all_spec.as_ptr()),
            },
        ];
        let _ = dialog.SetFileTypes(&filters);
        let _ = dialog.SetFileTypeIndex(1);
        let ext = HSTRING::from("pdf");
        let _ = dialog.SetDefaultExtension(&ext);

        // Abre na pasta do CV atual, se existir.
        if let Some(dir) = current.filter(|p| p.is_file()).and_then(|p| p.parent()) {
            let dir = HSTRING::from(dir.to_string_lossy().as_ref());
            if let Ok(folder) =
                SHCreateItemFromParsingName::<&HSTRING, Option<&IBindCtx>, IShellItem>(&dir, None)
            {
                let _ = dialog.SetFolder(&folder);
            }
        }

        // Cancelar devolve erro (HRESULT_FROM_WIN32(ERROR_CANCELLED)).
        dialog.Show(None).ok()?;
        let item: IShellItem = dialog.GetResult().ok()?;
        let raw = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = raw.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void));
        path
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn pick_pdf(_current: Option<&Path>) -> Option<PathBuf> {
        None
    }
}

/// Abre o seletor nativo e devolve o PDF escolhido.
///
/// `current` é usado apenas para abrir o diálogo na pasta do CV atual.
pub fn pick_pdf(current: Option<&Path>) -> Option<PathBuf> {
    imp::pick_pdf(current)
}
