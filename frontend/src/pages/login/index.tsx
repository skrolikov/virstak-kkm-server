import type { FormComponentMapType } from "./form-mode-context";

import logo from "#src/assets/svg/logo.svg?url";
import { usePreferences } from "#src/hooks/use-preferences";
import LayoutFooter from "#src/layout/layout-footer";
import { LanguageButton } from "#src/layout/layout-header/components/language-button";
import { ThemeButton } from "#src/layout/layout-header/components/theme-button";

import {
	Col,
	Row,
} from "antd";
import { AnimatePresence, motion } from "motion/react";
import { useMemo, useState } from "react";

import { FORM_COMPONENT_MAP } from "./constants";
import { FormModeContext } from "./form-mode-context";

export default function Login() {
	const { isDark } = usePreferences();
	const [formMode, setFormMode] = useState<FormComponentMapType>("login");

	const providedValue = useMemo(() => ({ formMode, setFormMode }), [formMode, setFormMode]);
	return (
		<div>
			<header className="flex absolute top-3 right-3 left-3 z-10 items-center">
				<div
					className="flex flex-1 items-center text-colorText"
				>
					<img alt="App Logo" src={logo} className="mr-2 w-11" />
					<h1 className="m-0 text-xl font-medium">
						{import.meta.env.VITE_GLOB_APP_TITLE}
					</h1>
				</div>
				<div className="flex items-center">
					{/* {layoutButtonTrigger} */}
					<ThemeButton size="large" />
					<LanguageButton size="large" className="px-2.75" />
				</div>
			</header>
			<div
				className="flex overflow-hidden items-center h-full"
				style={{
					background: isDark
						? "radial-gradient(1200px 600px at 50% -10%, rgba(61,220,151,0.16), transparent 55%), #0e1014"
						: "radial-gradient(1200px 600px at 50% -10%, rgba(31,138,76,0.18), transparent 55%), #f4f6f5",
				}}
			>
				<Row className="w-full h-screen">
					<Col
						xs={24}
						className="flex relative flex-col justify-center px-6 py-10"
					>
						<LayoutFooter className="absolute bottom-3 left-1/2 w-full -translate-x-1/2" />
						<div
							className="w-full sm:mx-auto md:max-w-md"
							style={{
								padding: 28,
								borderRadius: 28,
								background: isDark ? "rgba(23,26,31,0.86)" : "rgba(255,255,255,0.82)",
								boxShadow: "inset 0 0 0 1px rgba(255,255,255,0.08), 0 28px 80px rgba(0,0,0,0.28)",
							}}
						>
							<FormModeContext.Provider value={providedValue}>
								<AnimatePresence mode="wait" initial={false}>
									<motion.div
										key={formMode}
										initial={{ x: 30, opacity: 0 }}
										animate={{ x: 0, opacity: 1 }}
										exit={{ x: 0, opacity: 0 }}
										transition={{ duration: 0.3 }}
									>
										{FORM_COMPONENT_MAP[formMode]}
									</motion.div>
								</AnimatePresence>
							</FormModeContext.Provider>
						</div>
					</Col>
				</Row>
			</div>
		</div>
	);
}
