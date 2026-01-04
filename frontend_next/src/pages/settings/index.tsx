import { BasicContent } from "#src/components/basic-content";
import { fetchSettings, updateSettings, type ServerConfig } from "#src/api/home";
import { Button, Card, Form, Input, InputNumber, Space, message } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function SettingsPage() {
	const [form] = Form.useForm();
	const [loading, setLoading] = useState(false);
	const { t } = useTranslation();

	useEffect(() => {
		loadSettings();
	}, []);

	const loadSettings = async () => {
		try {
			const data = await fetchSettings();
			form.setFieldsValue({
				host: data.server.host,
				port: data.server.port,
				command_timeout: data.server.command_timeout,
			});
		} catch (error: any) {
			message.error(t("settings.error.load", "Error loading settings"));
		}
	};

	const onFinish = async (values: ServerConfig) => {
		setLoading(true);
		try {
			await updateSettings(values);
			message.success(t("settings.success.saved", "Settings saved"));
		} catch (error: any) {
			message.error(t("settings.error.save", "Error saving settings"));
		} finally {
			setLoading(false);
		}
	};

	return (
		<BasicContent>
			<div className="mb-6">
				<h1 className="text-2xl font-bold">{t("settings.title", "Server Settings")}</h1>
			</div>

			<Card>
				<Form
					form={form}
					layout="vertical"
					onFinish={onFinish}
					autoComplete="off"
				>
					<Form.Item
						name="host"
						label={t("settings.fields.host", "Server IP address")}
						rules={[{ required: true, message: t("settings.validation.host", "Enter IP address") }]}
					>
						<Input placeholder="127.0.0.1" />
					</Form.Item>

					<Form.Item
						name="port"
						label={t("settings.fields.port", "Server port")}
						rules={[{ required: true, message: t("settings.validation.port", "Enter port") }]}
					>
						<InputNumber min={1} max={65535} placeholder="8080" className="w-full" />
					</Form.Item>

					<Form.Item
						name="command_timeout"
						label={t("settings.fields.command_timeout", "Command timeout (seconds)")}
						rules={[{ required: true, message: t("settings.validation.timeout", "Enter timeout") }]}
					>
						<InputNumber min={1} max={300} placeholder="30" className="w-full" />
					</Form.Item>

					<Form.Item>
						<Space>
							<Button type="primary" htmlType="submit" loading={loading}>
								{t("settings.save", "Save")}
							</Button>
							<Button onClick={() => form.resetFields()}>
								{t("common.cancel", "Cancel")}
							</Button>
						</Space>
					</Form.Item>
				</Form>
			</Card>
		</BasicContent>
	);
}