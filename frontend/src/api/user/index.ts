import type { LoginInfo, UserInfoType } from "./types";

import { request } from "#src/utils/request";

export * from "./types";

export function fetchLogin(data: LoginInfo) {
	return request
		.post("auth/login", { json: data })
		.json<{ token: string, refresh_token: string, user: UserInfoType }>();
}

export function fetchLogout() {
	// OpenAPI doesn't have logout endpoint, just return success
	return Promise.resolve({ success: true });
}

export function fetchAsyncRoutes() {
	return Promise.resolve({
		code: 200,
		result: [
			{
				path: "/home",
				component: "/home/index.tsx",
				handle: {
					icon: "DashboardOutlined",
					title: "common.menu.dashboard",
					order: 10,
				},
			},
			{
				path: "/devices",
				component: "/devices/index.tsx",
				handle: {
					icon: "ClusterOutlined",
					title: "common.menu.devices",
					order: 20,
				},
			},
			{
				path: "/commands",
				component: "/commands/index.tsx",
				handle: {
					icon: "HistoryOutlined",
					title: "common.menu.commands",
					order: 25,
				},
			},
			{
				path: "/users",
				component: "/users/index.tsx",
				handle: {
					icon: "UserOutlined",
					title: "common.menu.users",
					order: 30,
				},
			},
			{
				path: "/settings",
				component: "/settings/index.tsx",
				handle: {
					icon: "SettingOutlined",
					title: "common.menu.settings",
					order: 40,
				},
			},
		],
		message: "ok",
		success: true,
	});
}

export function fetchUserInfo() {
	return request.get("auth/current").json<UserInfoType>();
}

export interface RefreshTokenResult {
	token: string
	refreshToken: string
}

export function fetchRefreshToken(data: { readonly refreshToken: string }) {
	return request.post("auth/refresh", { json: { refresh_token: data.refreshToken } }).json<{ token: string }>();
}
