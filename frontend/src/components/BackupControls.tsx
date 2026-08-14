import { Download, FileCheck2, RotateCcw, Upload } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useExportBackup } from "../queries/useExportBackup";
import { useRestoreBackup } from "../queries/useRestoreBackup";

export default function BackupControls({ canRestore }: { canRestore: boolean }) {
  const { t } = useTranslation();
  const exportBackup = useExportBackup();
  const restoreBackup = useRestoreBackup();

  const chooseBackup = (file?: File) => {
    if (
      file &&
      window.confirm(t("backup.restoreConfirm"))
    ) {
      restoreBackup.mutate(file);
    }
  };

  return (
    <div className="backup-controls [&>p]:[margin:-2px_0_15px] [&>p]:[color:var(--text-muted)] [&>p]:[font-size:11px] [&>p]:[line-height:1.5] [&>div]:[display:grid] [&>div]:[grid-template-columns:1fr_1fr] [&>div]:[gap:8px] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[justify-content:center] [&_button]:[gap:7px] [&_button]:[min-height:42px] [&_button]:[padding:9px_10px] [&_button]:[border:1px_solid_var(--separator)] [&_button]:[border-radius:12px] [&_button]:[color:var(--text)] [&_button]:[background:var(--surface-muted)] [&_button]:[font-size:10px] [&_button]:[font-weight:650] [&_button]:[text-align:center] [&_button]:[cursor:pointer] [&_label]:[display:flex] [&_label]:[align-items:center] [&_label]:[justify-content:center] [&_label]:[gap:7px] [&_label]:[min-height:42px] [&_label]:[padding:9px_10px] [&_label]:[border:1px_solid_var(--separator)] [&_label]:[border-radius:12px] [&_label]:[color:var(--text)] [&_label]:[background:var(--surface-muted)] [&_label]:[font-size:10px] [&_label]:[font-weight:650] [&_label]:[text-align:center] [&_label]:[cursor:pointer] [&_button:hover]:[border-color:#3478f666] [&_label:hover]:[border-color:#3478f666] [&_button:disabled]:[cursor:default] [&_button:disabled]:[opacity:0.55] [&_svg]:[width:15px] [&_svg]:[height:15px] [&_svg]:[flex:0_0_15px] [&_input]:[position:absolute] [&_input]:[width:1px] [&_input]:[height:1px] [&_input]:[overflow:hidden] [&_input]:[clip:rect(0,0,0,0)] [&_input]:[white-space:nowrap] [&_input]:[clip-path:inset(50%)] [&>small]:[display:flex] [&>small]:[align-items:center] [&>small]:[gap:6px] [&>small]:[margin-top:12px] [&>small]:[font-size:10px]">
      <p>{t("backup.help")}</p>
      <div>
        <button
          disabled={exportBackup.isPending}
          onClick={() => exportBackup.mutate()}
        >
          <Download />
          {exportBackup.isPending ? t("backup.preparing") : t("backup.download")}
        </button>
        {canRestore && (
          <label>
            <Upload />
            {restoreBackup.isPending ? t("backup.restoring") : t("backup.restore")}
            <input
              accept="application/json,.json"
              aria-label={t("backup.choose")}
              disabled={restoreBackup.isPending}
              onChange={(event) => chooseBackup(event.target.files?.[0])}
              type="file"
            />
          </label>
        )}
      </div>
      {exportBackup.isError && (
        <small className="backup-error [color:#bd4652]!"><RotateCcw />{t("backup.exportFailed")}</small>
      )}
      {restoreBackup.isError && (
        <small className="backup-error [color:#bd4652]!"><RotateCcw />{t("backup.restoreFailed")}</small>
      )}
      {restoreBackup.data && (
        <small className="backup-success [color:#28835f]!">
          <FileCheck2 />
          {t("backup.restored", { count: restoreBackup.data.devices })}
        </small>
      )}
    </div>
  );
}
