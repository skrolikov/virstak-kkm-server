import type { AppRouteRecordRaw } from "#src/router/types";

import { $t } from "#src/locales";
import { lazy } from "react";

const Settings = lazy(() => import("#src/pages/settings"));

const routes: AppRouteRecordRaw[] = [
	{
		path: "/settings",
		Component: Settings,
		handle: {
			icon: "SettingOutlined",
			title: $t("settings.title"),
			order: 30,
		},
	},
];

export default routes;
