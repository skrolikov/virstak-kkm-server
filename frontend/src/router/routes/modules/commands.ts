import type { AppRouteRecordRaw } from "#src/router/types";

import { $t } from "#src/locales";
import { lazy } from "react";

const Commands = lazy(() => import("#src/pages/commands"));

const routes: AppRouteRecordRaw[] = [
	{
		path: "/commands",
		Component: Commands,
		handle: {
			icon: "HistoryOutlined",
			title: $t("commands.title"),
			order: 22,
		},
	},
];

export default routes;
