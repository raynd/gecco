import { ColorSwash } from '../ColorSwash';
import { colorScale, colorScaleName, colorGradations } from './color-scale.module.scss';

type JSONValue = string | number | boolean | { [x: string]: JSONValue } | Array<JSONValue>;

interface ColorScalesProps {
	data: Array<JSONValue>;
}

export const ColorScales = ({ data }: ColorScalesProps) => {
	return (
		<>
			{data.map((color: JSONValue, index) => {
				const scale = Object.keys(color);
				const scaleName = Object.keys(color).toString();

				if (typeof scale === 'object') {
					return (
						<div key={index} className={colorScale}>
							<h2 className={colorScaleName}>
								<span>Skala </span>
								<span>{scaleName}</span>
							</h2>
							<div className={colorGradations} key={index}>
								<ColorSwashes scaleName={scaleName} colorGradations={Object.values(color)} />
							</div>
						</div>
					);
				}
			})}
		</>
	);
};

function ColorSwashes({
	scaleName,
	colorGradations,
}: {
	scaleName: string;
	colorGradations: Array<JSONValue>;
}): React.ReactNode {
	const colorSwashes = [];

	for (const [key, value] of Object.entries(colorGradations[0])) {
		colorSwashes.push(<ColorSwash key={key} name={`${scaleName}-${key}`} value={value} />);
	}

	return colorSwashes;
}
