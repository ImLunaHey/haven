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
    <div className="backup-controls">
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
        <small className="backup-error"><RotateCcw />{t("backup.exportFailed")}</small>
      )}
      {restoreBackup.isError && (
        <small className="backup-error"><RotateCcw />{t("backup.restoreFailed")}</small>
      )}
      {restoreBackup.data && (
        <small className="backup-success">
          <FileCheck2 />
          {t("backup.restored", { count: restoreBackup.data.devices })}
        </small>
      )}
    </div>
  );
}
