import { Workspace } from "./Workspace";
import { useState, useEffect } from "react";
import {
	House,
	History,
	ChartColumn,
	Settings,
	Monitor,
	Moon,
	Sun,
} from "lucide-react";
import logo from "../assets/wordmark.svg";
import icon from "../assets/icon.svg";

const dictionaries = {
	ru: {
		nav: ["Главная", "История", "Аналитика", "Настройки"],
		theme: "Оформление",
		themes: ["Системная", "Тёмная", "Светлая"],
		lang: "Язык",
		next: "Продолжить",
	},
	en: {
		nav: ["Home", "History", "Analytics", "Settings"],
		theme: "Appearance",
		themes: ["System", "Dark", "Light"],
		lang: "Language",
		next: "Continue",
	},
};
export function App() {
	const [lang, setLang] = useState<"ru" | "en">(
		localStorage.lang === "ru" ||
			(!localStorage.lang && navigator.language.startsWith("ru"))
			? "ru"
			: "en",
	);
	const [theme, setTheme] = useState(Number(localStorage.theme) || 0);
	const [ready, setReady] = useState(localStorage.ready === "1");
	const [page, setPage] = useState(0);
	const t = dictionaries[lang];
	useEffect(() => {
		document.documentElement.lang = lang;
		document.documentElement.dataset.theme = ["system", "dark", "light"][theme];
		localStorage.lang = lang;
		localStorage.theme = String(theme);
	}, [lang, theme]);
	const preferences = (
		<section>
			<h2>{t.theme}</h2>
			<div className="row">
				{[Monitor, Moon, Sun].map((Icon, i) => (
					<button
						type="button"
						key={t.themes[i]}
						aria-pressed={theme === i}
						onClick={() => setTheme(i)}
					>
						<Icon />
						{t.themes[i]}
					</button>
				))}
			</div>
			<h2>{t.lang}</h2>
			<div className="row">
				{(["ru", "en"] as const).map((l) => (
					<button
						type="button"
						key={l}
						aria-pressed={lang === l}
						onClick={() => setLang(l)}
					>
						{l === "ru" ? "Русский" : "English"}
					</button>
				))}
			</div>
		</section>
	);
	if (!ready)
		return (
			<main className="welcome">
				<article>
					<header>
						<img src={icon} width="56" alt="" />
						<img src={logo} width="174" alt="VULNEX" />
					</header>
					{preferences}
					<button
						type="button"
						className="primary"
						onClick={() => {
							localStorage.ready = "1";
							setReady(true);
						}}
					>
						{t.next}
					</button>
				</article>
			</main>
		);
	return (
		<div className="shell">
			<nav>
				<img src={logo} width="132" alt="VULNEX" />
				{[House, History, ChartColumn, Settings].map((Icon, i) => (
					<button
						type="button"
						key={t.nav[i]}
						aria-current={page === i ? "page" : undefined}
						onClick={() => setPage(i)}
					>
						<Icon />
						{t.nav[i]}
					</button>
				))}
			</nav>
			<main>
				<h1>{t.nav[page]}</h1>
				<Workspace page={page} ru={lang === "ru"} preferences={preferences} />
			</main>
		</div>
	);
}
