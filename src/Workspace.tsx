import { useState, useEffect, type ReactNode } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { FolderPlus, FolderOpen, ArrowRight, ChevronLeft } from "lucide-react";
type Finding = {
	start: number;
	rule: string;
	file: string;
	first: number;
	last: number;
	measured: number;
	limit: number;
	fingerprint: string;
};
type Report = {
	project: string;
	status: "completed" | "partial" | "cancelled" | "ready";
	files: number;
	parsed: number;
	invalid: number;
	skipped: number;
	limited: boolean;
	threshold: number;
	findings: Finding[];
};
type Entry = [number, Report, number];
export function Workspace({
	page,
	ru,
	preferences,
}: {
	page: number;
	ru: boolean;
	preferences: ReactNode;
}) {
	const l = (a: string, b: string) => (ru ? a : b);
	const [project, setProject] = useState<Report>();
	const [busy, setBusy] = useState("");
	const [done, setDone] = useState(0);
	const [error, setError] = useState("");
	const [chooser, choose] = useState(false);
	const [rows, setRows] = useState<Entry[]>([]);
	const [current, open] = useState<Report>();
	const [quality, toggle] = useState(true);
	const [limit, change] = useState(Number(localStorage.limit) || 80);
	const [confirm, ask] = useState(false);
	useEffect(() => {
		if (page !== 1) setRows([]);
		open(undefined);
		ask(false);
		choose(false);
		setError("");
	}, [page]);
	useEffect(() => {
		if (page === 1 && !busy) {
			let live = true;
			invoke<Entry[]>("history", { clear: false })
				.then((data) => {
					if (live) setRows(data);
				})
				.catch(() => {
					if (live) setError("storage");
				});
			return () => {
				live = false;
			};
		}
	}, [page, busy]);
	async function job(action: string) {
		setError("");
		setBusy(action);
		setDone(0);
		choose(false);
		const progress = new Channel<number>();
		progress.onmessage = setDone;
		try {
			const data = await invoke<Report | null>("job", {
				action,
				threshold: limit,
				progress,
			});
			setProject(data ?? undefined);
		} catch (e) {
			if (e !== "dismissed" && e !== "cancelled") setError(String(e));
		} finally {
			setBusy("");
		}
	}
	const states = {
		ready: l("Снимок готов", "Snapshot ready"),
		partial: l("Неполная проверка", "Partial review"),
		completed: l("Проверка завершена", "Completed"),
		cancelled: l("Отменено", "Cancelled"),
	};
	const storage = l(
		"Ошибка локальной истории. Проверьте свободное место.",
		"Local history unavailable. Check free disk space.",
	);
	const failure =
		error === "storage"
			? storage
			: error === "empty"
				? l("В папке нет файлов Rust", "No Rust files in folder")
				: l(
						"Не удалось выполнить операцию. Проверьте доступ к папке и размер файлов.",
						"Operation failed. Check folder access and file sizes.",
					);
	function summary(r: Report) {
		return (
			<div>
				<strong>{states[r.status]}</strong>
				<p>
					Rust · {l("Разобрано", "Parsed")} {r.parsed}/{r.files} ·{" "}
					{l("Замечания", "Findings")} {r.findings.length}
				</p>
				{(r.skipped + r.invalid > 0 || r.limited) && (
					<p>
						{l("Пропуски", "Skipped")} {r.skipped} ·{" "}
						{l("Ошибки синтаксиса", "Syntax errors")} {r.invalid}{" "}
						{r.limited && l("· Достигнут лимит", "· Limit reached")}
					</p>
				)}
			</div>
		);
	}
	return (
		<>
			{error && <p role="alert">{failure}</p>}
			{busy && (
				<article role="status">
					<h2>
						{busy === "run"
							? l("Разбор и проверка", "Parsing and reviewing")
							: l("Выбор и чтение папки", "Selecting and reading folder")}
					</h2>
					<progress
						max={project?.files}
						value={busy === "run" ? done : undefined}
					/>
					{busy === "run" && done}
					<button
						type="button"
						onClick={() => invoke("cancel").catch(() => setError("failed"))}
					>
						{l("Отменить", "Cancel")}
					</button>
				</article>
			)}
			{current ? (
				<>
					<button type="button" onClick={() => open(undefined)}>
						<ChevronLeft />
						{l("Назад", "Back")}
					</button>
					<article>
						{summary(current)}
						<p>
							#{current.project} · {l("Качество", "Quality")} ·{" "}
							{current.threshold} {l("строк", "lines")}
						</p>
						<Details report={current} ru={ru} />
					</article>
				</>
			) : page === 2 ? (
				<>
					{preferences}
					<h2>{l("Максимальная длина функции", "Maximum function length")}</h2>
					<select
						aria-label={l("Строки", "Lines")}
						value={limit}
						onChange={(e) => {
							localStorage.limit = e.target.value;
							change(Number(e.target.value));
						}}
					>
						{[10, 30, 50, 80, 100, 150, 200].map((n) => (
							<option key={n}>{n}</option>
						))}
					</select>
					<h2>{l("Локальная история", "Local history")}</h2>
					{confirm ? (
						<div className="row">
							<p>
								{l(
									"Удалить все сохранённые отчёты?",
									"Delete all saved reports?",
								)}
							</p>
							<button type="button" onClick={() => ask(false)}>
								{l("Нет", "No")}
							</button>
							<button
								type="button"
								onClick={async () => {
									try {
										await invoke("history", { clear: true });
										setRows([]);
										ask(false);
									} catch {
										setError("storage");
									}
								}}
							>
								{l("Удалить", "Delete")}
							</button>
						</div>
					) : (
						<button type="button" disabled={!!busy} onClick={() => ask(true)}>
							{l("Очистить историю", "Clear history")}
						</button>
					)}
				</>
			) : page === 1 ? (
				<>
					{!busy && !error && rows.length === 0 && (
						<p>{l("Нет сохранённых отчётов", "No saved reports")}</p>
					)}
					{rows.map(([time, r, id]) => (
						<article key={id}>
							<p>
								{new Date(time * 1000).toLocaleString(ru ? "ru" : "en")} · #
								{r.project}
							</p>
							{summary(r)}
							<button type="button" onClick={() => open(r)}>
								{l("Открыть отчёт", "Open report")}
							</button>
						</article>
					))}
				</>
			) : (
				!busy && (
					<div className="home">
						{chooser ? (
							<article>
								<h2>{l("Источник проекта", "Project source")}</h2>
								<div className="row">
									<button type="button" onClick={() => job("pick")}>
										<FolderOpen />
										{l("Папка", "Folder")}
									</button>
									<button type="button" disabled>
										ZIP
									</button>
									<button type="button" disabled>
										GitHub
									</button>
									<button type="button" onClick={() => choose(false)}>
										{l("Назад", "Back")}
									</button>
								</div>
							</article>
						) : project ? (
							<article>
								<h2>
									{l("Папка", "Folder")} · #{project.project}
								</h2>
								<p>
									Rust · {project.files} {l("файл(ов)", "files")}
								</p>
								<div className="row">
									<button type="button" onClick={() => choose(true)}>
										{l("Заменить", "Replace")}
									</button>
									<button type="button" onClick={() => job("remove")}>
										{l("Убрать", "Remove")}
									</button>
								</div>
							</article>
						) : (
							<button
								type="button"
								className="tile"
								onClick={() => choose(true)}
							>
								<FolderPlus />
								{l("Добавьте сюда вашу разработку", "Add your project here")}
							</button>
						)}
						<div className="row options">
							{[
								l("Безопасность", "Security"),
								l("Архитектура", "Architecture"),
								l("Качество", "Quality"),
								l("Зависимости", "Dependencies"),
							].map((name, i) => (
								<label key={name}>
									<input
										type="checkbox"
										checked={i === 2 && quality}
										disabled={i !== 2}
										onChange={(e) => toggle(e.target.checked)}
									/>
									{name}
								</label>
							))}
						</div>
						{!quality && <p>{l("Выберите категорию", "Choose a category")}</p>}
						<button
							type="button"
							className="primary"
							disabled={!project || !quality || chooser}
							onClick={() => job("run")}
						>
							{l("Начать аудит", "Start audit")}
							<ArrowRight />
						</button>
						{project && project.status !== "ready" && (
							<article>
								{summary(project)}
								<button type="button" onClick={() => open(project)}>
									{l("Открыть отчёт", "Open report")}
								</button>
							</article>
						)}
					</div>
				)
			)}
		</>
	);
}
function Details({ report, ru }: { report: Report; ru: boolean }) {
	const [query, search] = useState("");
	const [reverse, sort] = useState(false);
	const [picked, pick] = useState<Finding>();
	const l = (a: string, b: string) => (ru ? a : b);
	const title = (f: Finding) =>
		f.rule.startsWith("RS-LENGTH")
			? l("Длинная функция", "Long function")
			: l("Много параметров", "Many parameters");
	const items = report.findings
		.filter((f) =>
			(title(f) + f.file + f.rule).toLowerCase().includes(query.toLowerCase()),
		)
		.sort((a, b) => (a.first - b.first) * (reverse ? -1 : 1));
	return (
		<>
			<p>
				{l(
					"Только длина функций и число параметров. Имена и код скрыты.",
					"Only function length and parameter count. Names and code hidden.",
				)}
			</p>
			<div className="row">
				<input
					aria-label={l("Поиск", "Search")}
					placeholder={l("Поиск", "Search")}
					value={query}
					onChange={(e) => {
						search(e.target.value);
						pick(undefined);
					}}
				/>
				<button type="button" onClick={() => sort(!reverse)}>
					{l("Строка", "Line")} {reverse ? "↓" : "↑"}
				</button>
			</div>
			<div className="results">
				<section>
					{items.map((f) => (
						<button
							type="button"
							key={f.fingerprint + f.start}
							aria-pressed={picked === f}
							onClick={() => pick(f)}
						>
							{title(f)} · {f.file} · {f.first}
						</button>
					))}
				</section>
				{picked && (
					<aside>
						<strong>{picked.rule}</strong>
						<p>
							{picked.file} · {picked.first}–{picked.last}
						</p>
						<p>
							{l(
								"Низкая важность · высокая уверенность",
								"Low severity · high confidence",
							)}
						</p>
						<strong>
							{picked.measured} &gt; {picked.limit}
						</strong>
						<p>
							{picked.rule.startsWith("RS-LENGTH")
								? l(
										"Выделите самостоятельные шаги в функции. Подсчёт включает комментарии.",
										"Extract independent steps. The span includes comments.",
									)
								: l(
										"Сгруппируйте связанные параметры. Проверьте требования внешнего API.",
										"Group related parameters. Check external API constraints.",
									)}
						</p>
					</aside>
				)}
			</div>
		</>
	);
}
