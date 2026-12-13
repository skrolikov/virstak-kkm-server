import type { ServerConfig } from "#src/api/home";
import { fetchSettings, updateSettings, fetchVirstakStatus, pairVirstak } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { Alert, Button, Card, Form, Input, InputNumber, message, Space } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function SettingsPage() {
	const [form] = Form.useForm();
	const [loading, setLoading] = useState(false);
	const [code, setCode] = useState("");
	const [pairing, setPairing] = useState(false);
	const [link, setLink] = useState<{ online: boolean; detail: string } | null>(null);
	useEffect(() => {
		let active = true;
		const refresh = () => fetchVirstakStatus().then((value) => { if (active) setLink(value); }).catch(() => {});
		void refresh();
		const timer = setInterval(refresh, 3000);
		return () => { active = false; clearInterval(timer); };
	}, []);
	const connect = async () => {
		setPairing(true);
		try {
			await pairVirstak(code);
			setCode("");
			message.success("Компьютер привязан. Подключаемся к VIRSTAK…");
			setLink(await fetchVirstakStatus());
		} catch (error) {
			const response = (error as { response?: Response }).response;
			const body = response ? await response.clone().json().catch(() => null) : null;
			message.error(body?.error?.message || "Не удалось подключиться к VIRSTAK");
		} finally { setPairing(false); }
	};
	const { t } = useTranslation();

	const loadSettings = async () => {
		try {
			const data = await fetchSettings();
			form.setFieldsValue({
				host: data.server.host,
				port: data.server.port,
				command_timeout: data.server.command_timeout,
			});
		}
		catch {
			message.error(t("settings.error.load"));
		}
	};

	useEffect(() => {
		loadSettings();
	}, []);

	const onFinish = async (values: ServerConfig) => {
		setLoading(true);
		try {
			await updateSettings(values);
			message.success(t("settings.success.saved"));
		}
		catch {
			message.error(t("settings.error.save"));
		}
		finally {
			setLoading(false);
		}
	};

	return (
		<BasicContent>
			<Card title="Подключение к VIRSTAK" style={{ marginBottom: 16 }}>
				<Alert type={link?.online ? "success" : "info"} showIcon message={link?.detail || "Проверяем связь с VIRSTAK…"} />
				<p>В VIRSTAK выберите локацию, откройте «Финансы → Кассы» и нажмите «Подключить компьютер». Введите полученный код здесь.</p>
				<Space.Compact style={{ width: "100%", maxWidth: 440 }}>
					<Input aria-label="Код подключения" placeholder="AB12-CD34-EF56" value={code} onChange={(event) => setCode(event.target.value.toUpperCase())} maxLength={20} />
					<Button type="primary" loading={pairing} disabled={!code.trim()} onClick={() => void connect()}>Подключить</Button>
				</Space.Compact>
			</Card>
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
