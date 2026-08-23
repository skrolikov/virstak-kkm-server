import type { CommandHistoryItem } from "#src/api/home";
import { Scrollbar } from "#src/components/scrollbar";
import { Modal, Space, Tag, Typography } from "antd";
import { useTranslation } from "react-i18next";

export interface CommandHistoryDetailsModalProps {
	open: boolean
	item: CommandHistoryItem | null
	onClose: () => void
}

function renderStatusTag(status: string | undefined, notDefined: string) {
	const normalized = (status || "").toLowerCase();
	let color: "default" | "success" | "error" | "processing" | "warning" = "default";

	if (normalized === "completed")
		color = "success";
	else if (normalized === "failed")
		color = "error";
	else if (normalized === "processing")
		color = "processing";
	else if (normalized === "queued")
		color = "warning";

	return <Tag color={color}>{status || notDefined}</Tag>;
}

export function CommandHistoryDetailsModal(props: CommandHistoryDetailsModalProps) {
	const { open, item, onClose } = props;
	const { t } = useTranslation();
	const notDefined = t("commands.not_defined");

	return (
		<Modal
			title={t("commands.details.title")}
			open={open}
			onCancel={onClose}
			footer={null}
			width={900}
			centered
			classNames={{ body: "commands-history-modal__body" }}
		>
			{item && (
				<Scrollbar className="commands-history-modal__scroll">
					<Space direction="vertical" size="middle" className="commands-history-modal__stack">
						<Typography.Text strong className="commands-history-modal__summary">
							{t("commands.details.result")}
							:
							{" "}
							{renderStatusTag(item.status, notDefined)}
						</Typography.Text>

						<div className="commands-history-modal__field">
							<Typography.Text strong>{t("commands.details.request")}</Typography.Text>
							<pre className="json-pre">
								{JSON.stringify(item.request ?? notDefined, null, 2)}
							</pre>
						</div>

						<div className="commands-history-modal__field">
							<Typography.Text strong>{t("commands.details.response")}</Typography.Text>
							<pre className="json-pre">
								{JSON.stringify(item.response ?? notDefined, null, 2)}
							</pre>
						</div>

						<div className="commands-history-modal__field">
							<Typography.Text strong>{t("commands.details.execution_result")}</Typography.Text>
							<pre className="json-pre">
								{JSON.stringify(item.execution_result ?? notDefined, null, 2)}
							</pre>
						</div>
					</Space>
				</Scrollbar>
			)}
		</Modal>
	);
}
