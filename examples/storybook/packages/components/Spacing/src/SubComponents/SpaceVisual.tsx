import styles from '../spacing-usage.module.scss';
import { spaceVisualMargin, spaceVisualPadding, spaceVisualCustom } from './space-visual.module.scss';

interface SpaceVisualProps {
	children: React.ReactNode;
	spaceClassName: string;
}

export const SpaceVisualMargin = ({ children, spaceClassName }: SpaceVisualProps): JSX.Element => {
	return (
		<span className={`${spaceVisualMargin} ${styles[spaceClassName]}`}>
			<svg height="68" width="68" viewBox="0 0 68 68" preserveAspectRatio="none">
				<line x1="0" y1="0" x2="68" y2="68" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
				<line x1="68" y1="0" x2="0" y2="68" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
			</svg>

			<div style={{ position: 'absolute', padding: '2px' }}>{children}</div>
		</span>
	);
};

export const SpaceVisualPadding = ({ children, spaceClassName }: SpaceVisualProps): JSX.Element => {
	return (
		<span className={`${spaceVisualPadding} ${styles[spaceClassName]}`}>
			<svg height="68" width="68" viewBox="0 0 68 68" preserveAspectRatio="none">
				<rect width="68" height="68" style={{ fill: '#029cfd', strokeWidth: 0.2 }} />
				<line x1="0" y1="0" x2="68" y2="68" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
				<line x1="68" y1="0" x2="0" y2="68" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
			</svg>

			<div style={{ position: 'absolute', padding: '2px' }}>{children}</div>
		</span>
	);
};

export const SpaceVisualCustom = ({ children, spaceClassName }: SpaceVisualProps): JSX.Element => {
	return (
		<span className={`${spaceVisualCustom} ${styles[spaceClassName]}`}>
			<svg height="100%" width="100%" viewBox="0 0 100 100" preserveAspectRatio="none">
				<rect height="100%" width="100%" style={{ fill: '#029cfd', strokeWidth: 0.2 }} />
				<line x1="0" y1="0" x2="100" y2="100" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
				<line x1="100" y1="0" x2="0" y2="100" style={{ stroke: '#fff', strokeWidth: 0.2 }} />
			</svg>

			<div style={{ position: 'absolute', padding: '2px' }}>{children}</div>
		</span>
	);
};
