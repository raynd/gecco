import type { Manifest, ManifestToken } from '@packages/types/manifest';
import styles from './SpacingScale.module.scss';

interface SpacingScaleProps {
	manifest: Manifest;
}

const VP_ORDER = ['vps', 'vpxs', 'vpm', 'vpl', 'vpxl', 'vpxxl'];
const REF_VP = 'vpm';

/**
 * Get all viewport values for the first property of a token, ordered by VP_ORDER.
 * Returns `[{ vp, value, px }]` — or a single "static" entry if non-responsive.
 */
function getValues(
	token: ManifestToken,
): Array<{ vp: string; value: string; px?: string; isStatic: boolean }> {
	for (const prop of Object.values(token.properties)) {
		const keys = Object.keys(prop.values);
		if (keys.length === 1 && keys[0] === 'static') {
			const s = prop.values['static'];
			return [{ vp: 'static', value: s.value, px: s.px, isStatic: true }];
		}
		// Responsive — return in VP_ORDER, filling any defined viewports
		const ordered = VP_ORDER.filter(vp => prop.values[vp]).map(vp => ({
			vp,
			value: prop.values[vp].value,
			px: prop.values[vp].px,
			isStatic: false,
		}));
		if (ordered.length > 0) return ordered;
		// Unknown keys — return all in definition order
		return keys.map(vp => ({
			vp,
			value: prop.values[vp].value,
			px: prop.values[vp].px,
			isStatic: false,
		}));
	}
	return [];
}

/** Reference px value for sorting — prefer vpm, fallback to first available. */
function refPx(token: ManifestToken): number {
	for (const prop of Object.values(token.properties)) {
		const ref = prop.values[REF_VP] ?? prop.values['static'] ?? Object.values(prop.values)[0];
		if (ref?.px) return parseFloat(ref.px);
	}
	return 0;
}

function sortByPx(tokens: ManifestToken[]): ManifestToken[] {
	return [...tokens].sort((a, b) => refPx(a) - refPx(b));
}

export function SpacingScale({ manifest }: SpacingScaleProps) {
	const allTokens = sortByPx(manifest.groups.flatMap(g => g.tokens));

	const hasResponsive = allTokens.some(t => {
		const vals = getValues(t);
		return vals.length > 0 && !vals[0].isStatic;
	});

	const maxPx = allTokens.reduce((max, t) => Math.max(max, refPx(t)), 0);

	return (
		<div className={styles.root}>
			<div className={styles.header}>
				<h1 className={styles.title}>Spacing Scale</h1>
				<div className={styles.meta}>
					{hasResponsive && <span className={styles.badge}>responsive</span>}
					<span className={styles.badge}>{allTokens.length} steps</span>
					<span className={styles.badge}>artx {manifest.artxVersion}</span>
				</div>
			</div>

			{hasResponsive ? (
				/* ── Responsive layout ── */
				<div className={styles.responsiveList}>
					{allTokens.map(token => {
						const vals = getValues(token);
						const ref = vals.find(v => v.vp === REF_VP) ?? vals[0];
						const barWidth = maxPx > 0 ? (refPx(token) / maxPx) * 100 : 0;

						return (
							<div key={token.name} className={styles.responsiveRow}>
								<div className={styles.responsiveMeta}>
									<code className={styles.stepNum}>{token.name}</code>
									<code className={styles.varName}>{token.cssVar}</code>
								</div>

								<div className={styles.vpGrid}>
									{vals.map(({ vp, value, px }) => (
										<div
											key={vp}
											className={`${styles.vpCell} ${vp === REF_VP ? styles.vpCellRef : ''}`}
										>
											<span className={styles.vpName}>{vp}</span>
											<span className={styles.vpValue}>{value}</span>
											{px && <span className={styles.vpPx}>{px}</span>}
										</div>
									))}
								</div>

								<div className={styles.barWrap}>
									<span
										className={styles.bar}
										style={{ width: `${barWidth}%` }}
										title={`ref: ${ref?.value} · ${ref?.px}`}
									/>
								</div>
							</div>
						);
					})}
				</div>
			) : (
				/* ── Static layout ── */
				<div className={styles.table}>
					<div className={styles.tableHead}>
						<span className={styles.colStep}>step</span>
						<span className={styles.colRem}>rem</span>
						<span className={styles.colPx}>px</span>
						<span className={styles.colVar}>css variable</span>
						<span className={styles.colBar}>visual</span>
					</div>

					{allTokens.map(token => {
						const vals = getValues(token);
						const sv = vals[0];
						const barWidth = maxPx > 0 ? (refPx(token) / maxPx) * 100 : 0;

						return (
							<div key={token.name} className={styles.row}>
								<span className={styles.colStep}>
									<code className={styles.stepNum}>{token.name}</code>
								</span>
								<span className={styles.colRem}>
									<code>{sv?.value ?? '—'}</code>
								</span>
								<span className={styles.colPx}>
									<code className={styles.pxValue}>{sv?.px ?? '—'}</code>
								</span>
								<span className={styles.colVar}>
									<code className={styles.varName}>{token.cssVar}</code>
								</span>
								<span className={styles.colBar}>
									<span
										className={styles.bar}
										style={{ width: `${barWidth}%` }}
										title={`${sv?.px} · ${sv?.value}`}
									/>
								</span>
							</div>
						);
					})}
				</div>
			)}

			<div className={styles.footer}>
				<span className={styles.footerNote}>
					All values generated by artx · {manifest.generatedAt.slice(0, 10)}
				</span>
			</div>
		</div>
	);
}
