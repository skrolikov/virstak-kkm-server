import type { DashboardStats } from "#src/api/home";
import { fetchDashboardStats } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { DesktopOutlined, DisconnectOutlined, WifiOutlined } from "@ant-design/icons";
import { Card, Col, Row, Spin, Statistic } from "antd";

import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function Home() {
	const [stats, setStats] = useState<DashboardStats | null>(null);
	const [loading, setLoading] = useState(true);
	const { t } = useTranslation();

	const loadStats = async () => {
		try {
			const data = await fetchDashboardStats();
			setStats(data);
		}
		catch (error) {
			console.error("Failed to load dashboard stats:", error);
		}
		finally {
			setLoading(false);
		}
	};

	useEffect(() => {
		loadStats();
		const interval = setInterval(loadStats, 30000);
		return () => clearInterval(interval);
	}, []);

	if (loading && !stats) {
		return (
			<BasicContent>
				<div className="flex justify-center items-center h-64">
					<Spin size="large" />
				</div>
			</BasicContent>
		);
	}

	return (
		<BasicContent>
			<Row gutter={[16, 16]}>
				<Col xs={24} sm={12} lg={8}>
					<Card>
						<Statistic
							title={t("home.stats.totalDevices", "Total Devices")}
							value={stats?.total_devices ?? 0}
							prefix={<DesktopOutlined />}
						/>
					</Card>
				</Col>
				<Col xs={24} sm={12} lg={8}>
					<Card>
						<Statistic
							title={t("home.stats.online", "Online")}
							value={stats?.online_devices ?? 0}
							prefix={<WifiOutlined />}
							valueStyle={{ color: "#52c41a" }}
							suffix={`/ ${stats?.active_devices ?? 0}`}
						/>
					</Card>
				</Col>
				<Col xs={24} sm={12} lg={8}>
					<Card>
						<Statistic
							title={t("home.stats.offline", "Offline")}
							value={stats?.offline_devices ?? 0}
							prefix={<DisconnectOutlined />}
							valueStyle={{ color: "#ff4d4f" }}
							suffix={`/ ${stats?.active_devices ?? 0}`}
						/>
					</Card>
				</Col>
			</Row>

			<Card className="mt-6" title={t("home.welcome.title", "Welcome to Open KKM Server")}>
				<p>{t("home.welcome.description", "Cash equipment management system")}</p>
				<ul className="mt-4">
					<li>
						✅
						{" "}
						{t(
							"home.welcome.features.atol",
							"Atol and Shtrih-M fiscal register support",
						)}
					</li>
					<li>
						✅
						{" "}
						{t("home.welcome.features.api", "RESTful API for integration")}
					</li>
					<li>
						✅
						{" "}
						{t("home.welcome.features.queue", "Command queues for each device")}
					</li>
					<li>
						✅
						{" "}
						{t("home.welcome.features.history", "Complete operation history")}
					</li>
				</ul>
			</Card>
		</BasicContent>
	);
}
