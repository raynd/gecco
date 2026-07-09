import { colorSwash, definition } from './color-swash.module.scss';

interface ColorSwashProps {
	name: string;
	value: string;
}

export const ColorSwash = ({ name, value }: ColorSwashProps) => {
	return (
		<div>
			{name.startsWith('w') ? (
				<span
					className={colorSwash}
					style={{ backgroundColor: value, border: '1px solid var(--color-lg-40)' }}
				></span>
			) : (
				<span className={colorSwash} style={{ backgroundColor: value }}></span>
			)}
			<div>
				<dl className={definition}>
					<dt className={name}>Name</dt>
					<dd>{name}</dd>
				</dl>
				<dl className={definition}>
					<dt className={name}>Hex Wert</dt>
					<dd>{value}</dd>
				</dl>
			</div>
		</div>
	);
};
