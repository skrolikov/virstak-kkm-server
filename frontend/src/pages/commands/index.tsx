import type { CommandHistoryItem } from "#src/api/home";
import type { ProColumns } from "@ant-design/pro-components";

import { fetchCommandHistory } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { BasicTable } from "#src/components/basic-table";
import { App as AntdApp } from "antd";
import dayjs from "dayjs";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { CommandHistoryDetailsModal } from "./command-history-details-modal";

export default function CommandsPage() {
	const { message } = AntdApp.useApp();
	const [historyLoading, setHistoryLoading] = useState(false);
	const [commandHistory, setCommandHistory] = useState<CommandHistoryItem[]>([]);
	const [historyTotal, setHistoryTotal] = useState(0);
	const [historyPage, setHistoryPage] = useState(1);
	const [historyPageSize, setHistoryPageSize] = useState(25);
	const [historyDetailsVisible, setHistoryDetailsVisible] = useState(false);
	const [selectedHistoryItem, setSelectedHistoryItem] = useState<CommandHistoryItem | null>(null);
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
			message.error(t("commands.error.load"));
		}
		finally {
			setHistoryLoading(false);
		}
	};

	useEffect(() => {
		loadCommandHistory(1, historyPageSize);
	}, []);

	const renderOrUndefined = (value?: string | null) => value || t("commands.not_defined");
	const renderCommandLabel = (command?: string) => {
		if (!command)
			return t("commands.not_defined");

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

	const historyColumns = useMemo<ProColumns<CommandHistoryItem>[]>(() => [
		{
			title: t("commands.table.code"),
			dataIndex: "code",
			key: "code",
			render: (_, record) => renderOrUndefined(record.code),
		},
		{
			title: t("commands.table.date"),
			dataIndex: "date",
			key: "date",
			render: (_, record) => record.date ? dayjs(record.date).format("DD.MM.YYYY HH:mm:ss") : t("commands.not_defined"),
		},
		{
			title: t("commands.table.type"),
			dataIndex: "device_type",
			key: "device_type",
			render: (_, record) => renderOrUndefined(record.device_type),
		},
		{
			title: t("commands.table.model"),
			dataIndex: "model",
			key: "model",
			render: (_, record) => renderOrUndefined(record.model),
		},
		{
			title: t("commands.table.serial_number"),
			dataIndex: "serial_number",
			key: "serial_number",
			render: (_, record) => renderOrUndefined(record.serial_number),
		},
		{
			title: t("commands.table.command"),
			dataIndex: "command",
			key: "command",
			render: (_, record) => renderCommandLabel(record.command),
		},
	], [t]);

	const closeHistoryDetails = () => {
		setHistoryDetailsVisible(false);
		setSelectedHistoryItem(null);
	};

	return (
		<BasicContent className="commands-page h-full">
			<div className="commands-page__table-container h-full">
				<BasicTable<CommandHistoryItem>
					adaptive
					className="commands-page__table"
					columns={historyColumns}
					dataSource={commandHistory}
					loading={historyLoading}
					rowKey="id"
					search={false}
					options={{
						reload: () => loadCommandHistory(historyPage, historyPageSize),
					}}
					onRow={record => ({
						onClick: () => {
							setSelectedHistoryItem(record);
							setHistoryDetailsVisible(true);
						},
						className: "commands-page__table-row",
					})}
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

			<CommandHistoryDetailsModal
				open={historyDetailsVisible}
				item={selectedHistoryItem}
				onClose={closeHistoryDetails}
			/>
		</BasicContent>
	);
}
