import type { CommandHistoryItem } from "#src/api/home";
import { fetchCommandHistory } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { App as AntdApp, Modal, Space, Table, Tag, Typography } from "antd";
import dayjs from "dayjs";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

export default function CommandsPage() {
	const { message } = AntdApp.useApp();
	const [historyLoading, setHistoryLoading] = useState(false);
	const [commandHistory, setCommandHistory] = useState<CommandHistoryItem[]>([]);
	const [historyTotal, setHistoryTotal] = useState(0);
	const [historyPage, setHistoryPage] = useState(1);
	const [historyPageSize, setHistoryPageSize] = useState(25);
	const [historyDetailsVisible, setHistoryDetailsVisible] = useState(false);
	const [selectedHistoryItem, setSelectedHistoryItem] = useState<CommandHistoryItem | null>(null);
	const tableContainerRef = useRef<HTMLDivElement | null>(null);
	const { t } = useTranslation();

	const loadCommandHistory = async (page = historyPage, pageSize = historyPageSize) => {
		setHistoryLoading(true);
		try {
			const data = await fetchCommandHistory(page, pageSize);
			setCommandHistory(data.items);
			setHistoryTotal(data.total);
			setHistoryPage(data.page);
			setHistoryPageSize(data.page_size);
		}
		catch (error) {
			console.error("Error loading command history:", error);
			message.error(t("commands.error.load", "Ошибка загрузки истории команд"));
		}
		finally {
			setHistoryLoading(false);
		}
	};

	useEffect(() => {
		loadCommandHistory(1, historyPageSize);
	}, []);

	useEffect(() => {
		const container = tableContainerRef.current;
		if (!container)
			return;

		const updateHeight = () => {
			const scrollY = Math.max(container.clientHeight - 120, 200);
			container.style.setProperty("--commands-table-scroll-y", `${scrollY}px`);
		};

		updateHeight();
		const observer = new ResizeObserver(updateHeight);
		observer.observe(container);

		return () => {
			observer.disconnect();
		};
	}, []);

	const renderOrUndefined = (value?: string | null) => value || t("commands.not_defined", "Не определено");
	const renderStatusTag = (status?: string) => {
		const normalized = (status || "").toLowerCase();
		let color = "default";

		if (normalized === "completed")
			color = "success";
		else if (normalized === "failed")
			color = "error";
		else if (normalized === "processing")
			color = "processing";
		else if (normalized === "queued")
			color = "warning";

		return <Tag color={color}>{status || t("commands.not_defined", "Не определено")}</Tag>;
	};
	const renderCommandLabel = (command?: string) => {
		if (!command)
			return t("commands.not_defined", "Не определено");

		const commandLabels: Record<string, string> = {
			print_receipt: "Печать чека",
			open_shift: "Открытие смены",
			close_shift: "Закрытие смены",
			z_report: "Z-отчет",
			x_report: "X-отчет",
			get_status: "Статус устройства",
			get_serial_number: "Серийный номер",
		};

		return commandLabels[command] || command;
	};

	const historyColumns = useMemo(() => [
		{
			title: t("commands.table.code", "Код"),
			dataIndex: "code",
			key: "code",
			render: (value?: string) => renderOrUndefined(value),
		},
		{
			title: t("commands.table.date", "Дата"),
			dataIndex: "date",
			key: "date",
			render: (value: string) => value ? dayjs(value).format("DD.MM.YYYY HH:mm:ss") : t("commands.not_defined", "Не определено"),
		},
		{
			title: t("commands.table.type", "Тип"),
			dataIndex: "device_type",
			key: "device_type",
			render: (value?: string) => renderOrUndefined(value),
		},
		{
			title: t("commands.table.model", "Модель"),
			dataIndex: "model",
			key: "model",
			render: (value?: string) => renderOrUndefined(value),
		},
		{
			title: t("commands.table.serial_number", "Заводской №"),
			dataIndex: "serial_number",
			key: "serial_number",
			render: (value?: string) => renderOrUndefined(value),
		},
		{
			title: t("commands.table.command", "Команда"),
			dataIndex: "command",
			key: "command",
			render: (value?: string) => renderCommandLabel(value),
		},
	], [t]);

	return (
		<BasicContent className="h-full flex flex-col overflow-hidden">
			<div ref={tableContainerRef} className="flex-1 min-h-0 h-full overflow-hidden">
				<Table
					columns={historyColumns}
					dataSource={commandHistory}
					loading={historyLoading}
					style={{ height: "100%" }}
					rowKey="id"
					onRow={record => ({
						onClick: () => {
							setSelectedHistoryItem(record);
							setHistoryDetailsVisible(true);
						},
						style: { cursor: "pointer" },
					})}
					scroll={{ y: "var(--commands-table-scroll-y, 320px)" }}
					pagination={{
						current: historyPage,
						pageSize: historyPageSize,
						total: historyTotal,
						showSizeChanger: true,
						pageSizeOptions: ["10", "25", "50", "100"],
						onChange: (page, pageSize) => {
							loadCommandHistory(page, pageSize);
						},
					}}
				/>
			</div>

			<Modal
				title={t("commands.details.title", "Детали команды")}
				open={historyDetailsVisible}
				onCancel={() => {
					setHistoryDetailsVisible(false);
					setSelectedHistoryItem(null);
				}}
				footer={null}
				width={900}
				styles={{
					body: {
						maxHeight: "70vh",
						overflowY: "auto",
					},
				}}
			>
				{selectedHistoryItem && (
					<Space direction="vertical" size="middle" className="w-full">
						<Typography.Text strong>
							{t("commands.details.result", "Результат выполнения")}
							:
							{" "}
							{renderStatusTag(selectedHistoryItem.status)}
						</Typography.Text>

						<div>
							<Typography.Text strong>{t("commands.details.request", "Запрос")}</Typography.Text>
							<pre className="mt-2 bg-gray-50 p-3 rounded overflow-auto text-xs">
								{JSON.stringify(selectedHistoryItem.request ?? t("commands.not_defined", "Не определено"), null, 2)}
							</pre>
						</div>

						<div>
							<Typography.Text strong>{t("commands.details.response", "Ответ")}</Typography.Text>
							<pre className="mt-2 bg-gray-50 p-3 rounded overflow-auto text-xs">
								{JSON.stringify(selectedHistoryItem.response ?? t("commands.not_defined", "Не определено"), null, 2)}
							</pre>
						</div>

						<div>
							<Typography.Text strong>{t("commands.details.execution_result", "Результат выполнения")}</Typography.Text>
							<pre className="mt-2 bg-gray-50 p-3 rounded overflow-auto text-xs">
								{JSON.stringify(selectedHistoryItem.execution_result ?? t("commands.not_defined", "Не определено"), null, 2)}
							</pre>
						</div>
					</Space>
				)}
			</Modal>
		</BasicContent>
	);
}
