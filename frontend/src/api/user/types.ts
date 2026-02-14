import type { AppRouteRecordRaw } from "#src/router/types";

export interface AuthType {
	token: string
	refreshToken: string
}

export interface LoginInfo {
	username: string
	password: string
}

export type UserRole = "administrator" | "operator";

export interface UserInfoType {
	id: string
	username: string
	role: UserRole
	device_ids?: string[]
	email?: string
	// Legacy fields for compatibility
	avatar?: string
	roles?: string[]
	menus?: AppRouteRecordRaw[]
}

export interface AuthListProps {
	label: string
	name: string
	auth: string[]
}
