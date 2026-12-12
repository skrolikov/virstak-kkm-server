import type { ThemeConfig } from "antd";

/**
 * 自定义的Ant Design浅色主题配置
 *
 * English: Custom Ant Design light theme configuration
 *
 * @see https://ant.design/theme-editor-cn (中文版)
 * @see https://ant.design/docs/react/customize-theme-cn (中文版配置指南)
 * @see https://ant.design/theme-editor (English version)
 * @see https://ant.design/docs/react/customize-theme (English version configuration guide)
 */
export const customAntdLightTheme: ThemeConfig = {
	token: {
		colorPrimary: "#1F8A4C",
		borderRadius: 14,
		fontFamily: "Manrope, Segoe UI, sans-serif",
		colorBgLayout: "#f4f6f5",
	},
};

/**
 * 自定义的Ant Design深色主题配置
 *
 * English: Custom Ant Design dark theme configuration
 *
 * @see https://ant.design/theme-editor-cn (中文版)
 * @see https://ant.design/docs/react/customize-theme-cn (中文版配置指南)
 * @see https://ant.design/theme-editor (English version)
 * @see https://ant.design/docs/react/customize-theme (English version configuration guide)
 */
export const customAntdDarkTheme: ThemeConfig = {
	token: {
		colorPrimary: "#3DDC97",
		borderRadius: 14,
		fontFamily: "Manrope, Segoe UI, sans-serif",
		colorBgBase: "#0e1014",
		colorBgLayout: "#0e1014",
		colorBgContainer: "#171a1f",
		colorBorder: "rgba(255,255,255,0.08)",
	},
};
