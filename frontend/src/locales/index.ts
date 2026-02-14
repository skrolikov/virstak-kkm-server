import type { InitOptions } from "i18next";

import enUS from "antd/locale/en_US";
import ruRU from "antd/locale/ru_RU";
import i18next from "i18next";
import { initReactI18next } from "react-i18next";

import { getEnUsLang, getRuRuLang } from "./helper";

export * from "./t";

export type LanguageType = "en-US" | "ru-RU";

export const ANT_DESIGN_LOCALE = {
	"en-US": enUS,
	"ru-RU": ruRU,
};

export const i18nResources = {
	"en-US": {
		translation: getEnUsLang(),
	},
	"ru-RU": {
		translation: getRuRuLang(),
	},
};

export const i18nInitOptions: InitOptions = {
	lng: "ru-RU",
	resources: i18nResources,
	saveMissing: import.meta.env.DEV,
	missingKeyHandler: async (languages, namespace, translationKey) => {
		if (import.meta.env.PROD) {
			return;
		}
		const currentLanguage = i18next.language;
		if (!["404"].includes(translationKey) && import.meta.env.DEV) {
			console.warn(
				`[i18n] Not found '${translationKey}' key in '${currentLanguage}' locale messages.`,
			);
		}
	},
};

export const i18n = i18next.use(initReactI18next);

export function setupI18n() {
	i18n.init(i18nInitOptions);
	/**
	 * @see https://developer.mozilla.org/en-US/docs/Web/HTML/Global_attributes/lang
	 */
	i18next.on("languageChanged", (lng) => {
		document.documentElement.lang = lng;
	});
}
