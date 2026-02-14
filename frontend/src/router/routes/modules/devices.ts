import type { AppRouteRecordRaw } from "#src/router/types";

import { $t } from "#src/locales";
import { lazy } from "react";

const Devices = lazy(() => import("#src/pages/devices"));

const routes: AppRouteRecordRaw[] = [
	{
		path: "/devices",
		Component: Devices,
		handle: {
			icon: "ClusterOutlined",
			title: $t("devices.title"),
			order: 20,
		},
	},
];

export default routes;
