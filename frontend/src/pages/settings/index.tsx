import type { ServerConfig } from "#src/api/home";
import { fetchSettings, updateSettings } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { Button, Card, Form, Input, InputNumber, message, Space } from "antd";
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
		}
		catch (error: any) {
			message.error(t("settings.error.load"));
		}
	};

	const onFinish = async (values: ServerConfig) => {
		setLoading(true);
		try {
			await updateSettings(values);
			message.success(t("settings.success.saved"));
		}
		catch (error: any) {
			message.error(t("settings.error.save"));
		}
		finally {
			setLoading(false);
		}
	};

	return (
		<BasicContent>
			<Card>
				<Form
					form={form}
					layout="vertical"
					onFinish={onFinish}
					autoComplete="off"
				>
					<Form.Item
						name="host"
						label={t("settings.fields.host")}
						rules={[{ required: true, message: t("settings.validation.host") }]}
					>
						<Input placeholder="127.0.0.1" />
					</Form.Item>

					<Form.Item
						name="port"
						label={t("settings.fields.port")}
						rules={[{ required: true, message: t("settings.validation.port") }]}
					>
						<InputNumber min={1} max={65535} placeholder="8080" className="w-full" />
					</Form.Item>

					<Form.Item
						name="command_timeout"
						label={t("settings.fields.command_timeout")}
						rules={[{ required: true, message: t("settings.validation.timeout") }]}
					>
						<InputNumber min={1} max={300} placeholder="30" className="w-full" />
					</Form.Item>

					<Form.Item>
						<Space>
							<Button type="primary" htmlType="submit" loading={loading}>
								{t("settings.save")}
							</Button>
							<Button onClick={() => form.resetFields()}>
								{t("common.cancel")}
							</Button>
						</Space>
					</Form.Item>
				</Form>
			</Card>
		</BasicContent>
	);
}
