import { request } from "#src/utils/request";

export interface PieDataType {
	value: number
	code: string
}

export interface DashboardStats {
	total_devices: number
	active_devices: number
	inactive_devices: number
	online_devices: number
	offline_devices: number
}

export enum DeviceProtocol {
	Atol = "atol",
	ShtrihM = "shtrih_m",
	KktEmulator = "kkt_emulator",
	GenericComDisplay = "generic_com_display",
	GenericUsbHidDisplay = "generic_usb_hid_display",
}

export enum DeviceType {
	FiscalRegister = "fiscal_register",
	AcquiringTerminal = "acquiring_terminal",
	CustomerDisplay = "customer_display",
}

export interface Device {
	id: string
	name: string
	device_type: DeviceType
	protocol: DeviceProtocol
	connection_params: any
	serial_number?: string
	is_active: boolean
	created_at: string
	updated_at: string
}

export interface CommandHistoryItem {
	id: string
	code?: string
	date: string
	device_type?: string
	model?: string
	serial_number?: string
	command: string
	status: string
	request: any
	response?: any
	execution_result?: any
}

export interface CommandHistoryListResponse {
	page: number
	page_size: number
	total: number
	items: CommandHistoryItem[]
}
export function fetchPie(data: { by: string | number }) {
	return request
		.get("home/pie", { searchParams: data })
		.json<ApiResponse<PieDataType[]>>();
}

export function fetchLine(data: { range: string }) {
	return request
		.post("home/line", { json: data })
		.json<ApiResponse<string[]>>();
}

export function fetchDashboardStats() {
	return request
		.get("dashboard/stats")
		.json<DashboardStats>();
}

export interface DeviceLink {
	device_id: string
	online: boolean
	detail: string
	checked_at: string
}

export function fetchDevices() {
	return request
		.get("devices")
		.json<Device[]>();
}

export function fetchDeviceLinks() {
	return request.get("device-links").json<DeviceLink[]>();
}

export function fetchDevice(id: string) {
	return request
		.get(`devices/${id}`)
		.json<Device>();
}

export function createDevice(device: Partial<Device>) {
	return request
		.post("devices", { json: device })
		.json<Device>();
}

export function updateDevice(id: string, device: Partial<Device>) {
	return request
		.put(`devices/${id}`, { json: device })
		.json<Device>();
}

export function deleteDevice(id: string) {
	return request.delete(`devices/${id}`);
}

export function fetchDeviceStatus(id: string) {
	return request
		.get(`devices/${id}/status`)
		.json<any>();
}

export function testDeviceConnection(protocol: string, connectionParams: any, deviceId?: string) {
	return request
		.post("devices/test-params", {
			json: {
				protocol,
				connection_params: connectionParams,
				device_id: deviceId,
			},
		})
		.json<{
		success: boolean
		message: string
		serial_number?: string
		model?: string
	}>();
}

export function fetchCommandHistory(page = 1, pageSize = 25) {
	return request
		.get("v1/commands", { searchParams: { page, page_size: pageSize } })
		.json<CommandHistoryListResponse>();
}

export interface DeviceTypeInfo {
	value: string
	label: string
	description: string
}

export interface DeviceProtocolInfo {
	value: string
	label: string
	description: string
	category: string
	disabled: boolean
}

export function fetchDeviceTypes() {
	return request
		.get("device-types")
		.json<DeviceTypeInfo[]>();
}

export function fetchDeviceProtocols() {
	return request
		.get("device-protocols")
		.json<DeviceProtocolInfo[]>();
}

// Settings API
export interface ServerConfig {
	host: string
	port: number
	command_timeout: number
}

export interface SettingsConfig {
	server: ServerConfig
	virstak: { enabled: boolean; core_url: string; location_id: string; agent_token?: string }
}

export function fetchSettings() {
	return request
		.get("settings")
		.json<SettingsConfig>();
}

export function updateSettings(settings: Partial<ServerConfig>) {
	return request
		.put("settings", { json: settings })
		.json<SettingsConfig>();
}

export function fetchVirstakStatus() {
	return request.get("virstak/status").json<{ online: boolean; detail: string; has_token: boolean }>();
}

export function pairVirstak(code: string) {
	return request.post("virstak/pair", { json: { code } }).json<{ paired: boolean }>();
}

// Users API
export interface User {
	id: string
	username: string
	email?: string
	role: "administrator" | "operator"
	is_active: boolean
	device_ids: string[]
	last_login?: string
	created_at: string
}

export function fetchUsers() {
	return request
		.get("users")
		.json<User[]>();
}

export function fetchUser(id: string) {
	return request
		.get(`users/${id}`)
		.json<User>();
}

export function createUser(user: {
	username: string
	password: string
	email?: string
	role: "administrator" | "operator"
	device_ids?: string[]
}) {
	return request
		.post("users", { json: user })
		.json<User>();
}

export function updateUser(id: string, user: {
	username?: string
	password?: string
	email?: string
	role?: "administrator" | "operator"
	is_active?: boolean
	device_ids?: string[]
}) {
	return request
		.put(`users/${id}`, { json: user })
		.json<User>();
}

export function deleteUser(id: string) {
	return request.delete(`users/${id}`);
}
