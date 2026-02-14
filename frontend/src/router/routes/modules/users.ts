import type { AppRouteRecordRaw } from "#src/router/types";

import { $t } from "#src/locales";
import { lazy } from "react";

const Users = lazy(() => import("#src/pages/users"));

const routes: AppRouteRecordRaw[] = [
	{
		path: "/users",
		Component: Users,
		handle: {
			icon: "UserOutlined",
			title: $t("users.title"),
			order: 25,
		},
	},
];

export default routes;
