import { Analytics } from "./analytics";
import { useState, useEffect, type ReactNode } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { FolderPlus, FolderOpen, ArrowRight, ChevronLeft } from "lucide-react";
type Finding = {
	occurrence_id?: string;
	evidence?: {
		category: "quality" | "architecture" | "security";
		severity: "low" | "info";
		basis: "syntax_count" | "local_flow" | "manual_review";
	};
	start: number;
	rule: string;
	file: string;
	first: number;
	last: number;
	measured: number;
	limit: number;
	fingerprint: string;
};
const categories = [
	"security",
	"architecture",
	"quality",
	"dependencies",
] as const;
type Profile = Record<(typeof categories)[number], boolean>;
type CargoSummary = {
	catalog?: { as_of: string; count: number; complete: boolean };
	manifests: number;
	declarations: number;
	locks: number;
	packages: number;
	edges: number;
	unresolved: number;
	max_fanout: number;
	cycles: number;
	checked: number;
	unsupported: number;
	matches: {
		occurrence_id?: string;
		lock_id?: string;
		id: string;
		package: string;
		version: string;
		fixed: string;
		modified: string;
	}[];
};
type Report = {
	ignored_files?: number;
	parsed_languages?: Record<string, number>;
	totalFiles?: number;
	saveError?: string;
	reasons?: string[];
	inventory?: Record<string, number>;
	profile?: Profile;
	cargo?: CargoSummary;
	cargoFiles?: number;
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
	const [before, cursor] = useState<number>();
	const [more, setMore] = useState(false);
	const [loading, load] = useState(false);
	const [current, open] = useState<Report>();
	const [profile, toggle] = useState<Profile>({
		security: true,
		architecture: true,
		quality: true,
		dependencies: true,
	});
	const [snapshot, setSnapshot] = useState({ sources: 0, cargo: 0 });
	const selected = categories.some((key) => profile[key]);
	const scope =
		(profile.quality || profile.security || profile.architecture
			? snapshot.sources
			: 0) +
		(profile.dependencies || profile.architecture ? snapshot.cargo : 0);
	const labels = [
		l("Безопасность", "Security"),
		l("Архитектура", "Architecture"),
		l("Качество", "Quality"),
		l("Зависимости", "Dependencies"),
	];
	const [limit, change] = useState(Number(localStorage.limit) || 80);
	const [confirm, ask] = useState(false);
	useEffect(() => {
		document.documentElement.scrollTop = 0;
		if (page !== 1) {
			setRows([]);
			cursor(undefined);
			setMore(false);
		}
		open(undefined);
		ask(false);
		choose(false);
		setError("");
	}, [page]);
	useEffect(() => {
		if (page === 1 && !busy) {
			let live = true;
			load(true);
			invoke<Entry[]>("history", { clear: false, before: before ?? null })
				.then((data) => {
					if (live) {
						setRows((old) => (before ? [...old, ...data] : data));
						setMore(data.length === 5);
					}
				})
				.catch((e) => {
					if (live) setError(String(e));
				})
				.finally(() => {
					if (live) load(false);
				});
			return () => {
				live = false;
			};
		}
	}, [page, busy, before]);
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
				profile,
				progress,
			});
			if (action === "retry") {
				setProject((prev) => (prev ? { ...prev, saveError: undefined } : prev));
				return;
			}
			if (data && (action === "pick" || data.totalFiles !== undefined)) {
				const cargo = data.cargoFiles ?? 0;
				setSnapshot({
					sources: (data.totalFiles ?? data.files) - cargo,
					cargo,
				});
			}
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
	const problems: Record<string, string> = {
		storage,
		corrupt: l("Повреждён отчёт истории", "Damaged history entry"),
		oversized: l("Отчёт превышает 1 МиБ", "Report exceeds 1 MiB"),
		scope: l(
			"В выбранных категориях больше нет файлов",
			"No files remain for the selected categories",
		),
		empty: l("Нет поддерживаемых файлов", "No supported files"),
		unreadable: l("Не удалось прочитать файлы", "Could not read files"),
	};
	const failure =
		problems[error] ??
		l(
			"Операция не удалась. Проверьте доступ к папке.",
			"Operation failed. Check folder access.",
		);
	const reasons: Record<string, string> = {
		unsupported_profile: l(
			"Проверки архитектуры и безопасности исходников доступны только для Rust",
			"Source architecture and security checks cover Rust only",
		),
		missing_lock: l("Нет Cargo.lock", "Missing Cargo.lock"),
		catalog_error: l("Ошибка каталога", "Catalog unavailable"),
		unsupported_packages: l(
			"Есть пакеты вне покрытия",
			"Some packages outside coverage",
		),
		unresolved: l("Есть неразрешённые связи", "Unresolved edges"),
		changed: l("Файл изменился при чтении", "File changed during read"),
		deadline: l("Истекло время", "Time budget reached"),
		finding_limit: l("Лимит замечаний", "Finding limit"),
		index_limit: l("Лимит индекса", "Index limit"),
		analysis_limit: l("Лимит анализа", "Analysis limit"),
	};
	function summary(r: Report) {
		return (
			<div>
				<strong>{states[r.status]}</strong>
				<p>
					{l("Разобрано", "Parsed")} {r.parsed}/{r.files} ·{" "}
					{l("Замечания", "Findings")}{" "}
					{r.findings.length + (r.cargo?.matches.length ?? 0)}
				</p>
				{r.profile?.dependencies && r.cargo?.catalog && (
					<p>
						{r.cargo.catalog.complete
							? "RustSec"
							: l("Неполная база RustSec", "Limited RustSec catalog")}{" "}
						· {r.cargo.catalog.count} · {r.cargo.catalog.as_of}
					</p>
				)}
				{r.reasons
					?.filter((k) => reasons[k])
					.map((k) => (
						<p key={k}>{reasons[k]}</p>
					))}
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
						max={scope || 1}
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
					<article className="report">
						{summary(current)}
						{current.inventory && (
							<p>
								{Object.entries(current.inventory)
									.map(
										([name, count]) =>
											name +
											" · " +
											(current.parsed_languages?.[name] ?? 0) +
											"/" +
											count,
									)
									.join(" ")}
								 {l("Другие файлы", "Other files")} ·{" "}
								{current.ignored_files ?? 0}
							</p>
						)}
						<p>
							#<span data-private>{current.project}</span> ·{" "}
							{categories
								.map((k, i) => (current.profile?.[k] ? labels[i] : null))
								.filter(Boolean)
								.join(" · ") || labels[2]}
							{current.profile?.quality !== false && (
								<>
									{" "}
									· {current.threshold} {l("строк", "lines")}
								</>
							)}
						</p>
						{current.cargo && (
							<CargoView
								data={current.cargo}
								profile={current.profile}
								ru={ru}
							/>
						)}
						<Details report={current} ru={ru} />
					</article>
				</>
			) : page === 2 ? (
				!busy && <Analytics project={project?.project} ru={ru} />
			) : page === 3 ? (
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
					{!busy && !loading && !error && rows.length === 0 && (
						<p>{l("Нет сохранённых отчётов", "No saved reports")}</p>
					)}
					{rows.map(([time, r, id]) => (
						<article key={id}>
							<p>
								{new Date(time * 1000).toLocaleString(ru ? "ru" : "en")} · #
								<span data-private>{r.project}</span>
							</p>
							{summary(r)}
							<button
								type="button"
								onClick={() => {
									document.documentElement.scrollTop = 0;
									open(r);
								}}
							>
								{l("Открыть отчёт", "Open report")}
							</button>
						</article>
					))}
					{more && !error && rows.length < 20 && (
						<button
							type="button"
							disabled={loading}
							onClick={() => cursor(rows.at(-1)?.[2])}
						>
							{l("Ещё", "Load more")}
						</button>
					)}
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
									<button type="button" onClick={() => choose(false)}>
										{l("Назад", "Back")}
									</button>
								</div>
							</article>
						) : project ? (
							<article>
								<h2>
									{l("Папка", "Folder")} ·{" "}
									<span data-private>#{project.project}</span>
								</h2>
								<p>
									{Object.entries(project.inventory ?? {})
										.map(([lang, count]) => `${lang} · ${count}`)
										.join(" ") ||
										`${l("Исходники", "Sources")} · ${snapshot.sources}`}
									{" "} Cargo · {snapshot.cargo}
								</p>
								<div className="row">
									<button
										type="button"
										disabled={!!project.saveError}
										onClick={() => choose(true)}
									>
										{l("Заменить", "Replace")}
									</button>
									<button
										type="button"
										onClick={() => {
											if (
												!project.saveError ||
												window.confirm(
													l(
														"Удалить несохранённый отчёт?",
														"Discard unsaved report?",
													),
												)
											)
												void job("remove");
										}}
									>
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
							{labels.map((name, i) => (
								<label key={name}>
									<input
										type="checkbox"
										checked={profile[categories[i]]}
										onChange={(e) =>
											toggle({ ...profile, [categories[i]]: e.target.checked })
										}
									/>
									{name}
								</label>
							))}
						</div>
						{selected && project && !scope && (
							<p>
								{l(
									"Нет файлов для выбранных категорий",
									"No files for selected categories",
								)}
							</p>
						)}
						{!selected && <p>{l("Выберите категорию", "Choose a category")}</p>}
						<button
							type="button"
							className="primary"
							disabled={!project || !!project.saveError || !scope || chooser}
							onClick={() => job("run")}
						>
							{l("Начать аудит", "Start audit")}
							<ArrowRight />
						</button>
						{project && project.status !== "ready" && (
							<article>
								{summary(project)}
								{project.saveError && (
									<>
										<p role="alert">
											{l(
												"Отчёт только в памяти. При выходе он будет потерян.",
												"Report only in memory. Closing will discard it.",
											)}{" "}
											{problems[project.saveError] ?? storage}
										</p>
										<button type="button" onClick={() => job("retry")}>
											{l("Повторить сохранение", "Retry save")}
										</button>
									</>
								)}
								<button
									type="button"
									onClick={() => {
										document.documentElement.scrollTop = 0;
										open(project);
									}}
								>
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
	const rules: Record<string, [string, string]> = {
		"RS-LENGTH@1": [
			l("Длинная функция", "Long function"),
			l(
				"Выделите самостоятельные шаги. Учитываются и комментарии.",
				"Extract independent steps. The span includes comments.",
			),
		],
		"RS-PARAMS@1": [
			l("Много параметров", "Many parameters"),
			l(
				"Сгруппируйте связанные параметры. Проверьте внешний API.",
				"Group related parameters. Check external API constraints.",
			),
		],
		"RS-DEBUG-OUTPUT@1": [
			l("Отладочный вывод", "Debug output"),
			l(
				"Проверьте, что в вывод не попадают личные данные. Значения скрыты. Макрос может быть переопределён.",
				"Review output for private data. Values are hidden. The macro may be shadowed.",
			),
		],
		"RS-UNSAFE-REVIEW@1": [
			l("Блок unsafe", "Unsafe block"),
			l(
				"Проверьте и задокументируйте условия корректности. Наличие блока само по себе не доказывает ошибку.",
				"Review and document the safety invariants. The block alone does not establish a defect.",
			),
		],
		"RS-PARSE-DISCARD@1": [
			l("Результат parse отброшен", "Discarded parse result"),
			l(
				"Обработайте результат явно. Тип метода не проверяется.",
				"Handle the result explicitly. The method type is unresolved.",
			),
		],
		"RS-MODULE-WIDTH@1": [
			l("Много дочерних модулей", "Module fan-out"),
			l(
				"Проверьте границы модулей. Учитываются все конфигурации.",
				"Review module boundaries. Counts include all configurations.",
			),
		],
	};
	rules["FN-LENGTH@1"] = rules["RS-LENGTH@1"];
	rules["FLOW-AFTER-RETURN@1"] = [
		l("Оператор после возврата", "Statement after return"),
		l(
			"Проверьте переходы. Предыдущий оператор завершает локальный путь. Макросы и внешние переходы не разрешены.",
			"Check the control flow. The previous statement returns on all modeled paths. Macros and external jumps are unresolved.",
		),
	];
	rules["RS-INITIAL-OVERWRITE@1"] = [
		l("Начальное значение перезаписано", "Initial value overwritten"),
		l(
			"Во всех рассмотренных ветвях присваивается другой литерал до чтения. Проверьте, можно ли отложить инициализацию.",
			"All modeled paths assign a literal before reading the initial value. Check whether initialization can be delayed.",
		),
	];
	const title = (f: Finding) => rules[f.rule]?.[0] ?? f.rule;
	const evidence = picked?.evidence;
	const severity =
		evidence?.severity === "low"
			? l("Низкая важность", "Low severity")
			: l("Сведения", "Info");
	const category = {
		security: l("Безопасность", "Security"),
		architecture: l("Архитектура", "Architecture"),
		quality: l("Качество", "Quality"),
	};
	const basis = {
		syntax_count: l("Измерение по синтаксису", "Syntax measurement"),
		manual_review: l("Ручная проверка", "Manual review"),
		local_flow: l("Локальные ветви", "Local branches"),
	};
	const items = report.findings
		.filter((f) =>
			(title(f) + f.file + f.rule).toLowerCase().includes(query.toLowerCase()),
		)
		.sort((a, b) => (a.first - b.first) * (reverse ? -1 : 1));
	return (
		<>
			<p>{l("Имена и код скрыты.", "Names and code hidden.")}</p>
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
							key={f.occurrence_id || f.fingerprint + f.start}
							aria-pressed={picked === f}
							onClick={() => pick(f)}
						>
							{title(f)} · <span data-private>{f.file}</span> · {f.first}
						</button>
					))}
				</section>
				{picked && (
					<aside>
						<strong>{picked.rule}</strong>
						<p>
							<span data-private>{picked.file}</span> · {picked.first}–
							{picked.last}
						</p>
						<p>
							{evidence
								? [
										category[evidence.category],
										severity,
										basis[evidence.basis],
									].join(" · ")
								: l(
										"Старый отчёт без оценки",
										"Legacy report without assessment",
									)}
						</p>
						{evidence?.basis === "syntax_count" && (
							<strong>
								{picked.measured} &gt; {picked.limit}
							</strong>
						)}
						<p>{rules[picked.rule]?.[1]}</p>
					</aside>
				)}
			</div>
		</>
	);
}

function CargoView({
	data: d,
	profile,
	ru,
}: {
	data: CargoSummary;
	profile?: Profile;
	ru: boolean;
}) {
	const l = (a: string, b: string) => (ru ? a : b);
	return (
		<section className="cargo">
			<h2>Cargo</h2>
			<p>
				Cargo.toml · {d.manifests}
				{" "}
				{l("Объявления", "Declarations")} · {d.declarations}
				{" "}Cargo.lock · {d.locks}
			</p>
			{d.locks === 0 ? (
				<p>
					{l(
						"Нет прочитанного Cargo.lock. Версии неизвестны.",
						"No readable Cargo.lock. Versions unknown.",
					)}
				</p>
			) : (
				<>
					{profile?.architecture && (
						<p>
							{l("Пакеты", "Packages")} · {d.packages}
							{" "}
							{l("Связи", "Edges")} · {d.edges}
							{" "}
							{l("Макс. связей", "Max fan-out")} · {d.max_fanout}
							{" "}
							{l("Циклические группы", "Cyclic groups")} · {d.cycles}
							{" "}
							{l("Не разрешено", "Unresolved")} · {d.unresolved}
						</p>
					)}
					{profile?.dependencies && (
						<>
							<p>
								{l("Сверено", "Compared")} · {d.checked}
								{" "}
								{l("Вне покрытия", "Outside coverage")} · {d.unsupported}
								{" "}
								{l("Совпадения", "Matches")} · {d.matches.length}
							</p>
							{d.matches.map((a, i) => (
								<details
									key={a.occurrence_id || [a.id, a.version, i].join("-")}
								>
									<summary>
										{a.id} · {a.package} {a.version}{" "}
										{a.lock_id && <span data-private>#{a.lock_id}</span>}
									</summary>
									<p>
										{l(
											"Сверьте применимость и совместимость обновления. Граница исправления",
											"Review applicability and compatibility. Fixed boundary",
										)}{" "}
										· {a.fixed}
										{" "}RustSec / OSV · {a.modified.slice(0, 10)}
									</p>
								</details>
							))}
						</>
					)}
				</>
			)}
		</section>
	);
}
