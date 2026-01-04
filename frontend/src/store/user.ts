import type { UserInfoType } from "#src/api/user/types";
import { fetchUserInfo } from "#src/api/user";

import { create } from "zustand";

const initialState = {
	id: "",
	username: "",
	role: "operator" as const,
	device_ids: [],
	email: "",
	avatar: "",
	roles: [],
};

type UserState = UserInfoType;

interface UserAction {
	getUserInfo: () => Promise<UserInfoType>
	setUserInfo: (userInfo: UserInfoType) => void
	reset: () => void
};

export const useUserStore = create<UserState & UserAction>()(

	set => ({
		...initialState,

		getUserInfo: async () => {
			const response = await fetchUserInfo();
			set({
				...response,
			});
			return response;
		},

		setUserInfo: (userInfo) => {
			set({
				...userInfo,
			});
		},

		reset: () => {
			return set({
				...initialState,
			});
		},

	}),

);
