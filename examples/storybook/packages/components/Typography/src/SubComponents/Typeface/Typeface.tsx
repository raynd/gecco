import { propertiesTable, typefaceDummy, typefaceItem, typefaceName } from './typeface.module.scss';

type Sizes = {
	[key: string]: {
		size: string;
		[key: string]: string;
	};
};

type JSONValue = string | number | boolean | { [x: string]: JSONValue } | Array<JSONValue>;

interface TypefaceProps {
	cssClass: string;
	legendIsShown: boolean;
	name: string;
	properties: JSONValue;
	sizeName: string;
	sizes: Sizes;
}

const TextPattern = () => (
	<>
		ABCDEFGHIJKLMNOPQRSTUVWXYZ
		<br />
		abcdefghijklmnopqrstuvwxyz 1234567890 (.,;?!$€&„”*)
	</>
);

const pixelRepresentation = (val: string): string =>
	(+val.replace(/rem/, '') * 10)
		.toFixed(2)
		.toString()
		.replace(/\.00/g, '')
		.replace(/\.([1-9])0/g, '.$1') + 'px';

export const Typeface = ({ cssClass, legendIsShown, name, sizeName, sizes, properties }: TypefaceProps) => {
	const viewPorts = Object.keys(sizes);
	const sizeValues = Object.values(sizes);
	const propertyNames = Object.keys(properties);
	const propertyValues = Object.values(properties);

	return (
		<div className={typefaceItem}>
			<h2 className={typefaceName}>
				<span>Typeface </span>
				{name}
			</h2>
			<p className={`${typefaceDummy} ${cssClass}`}>
				<TextPattern />
			</p>
			{legendIsShown && (
				<table className={propertiesTable}>
					<caption>Spezifikation</caption>
					<thead>
						<tr>
							<th scope="col">css class</th>
							<th scope="col">size name</th>
							{viewPorts.map((item, index) => (
								<th key={index} scope="col">
									{item}
								</th>
							))}
							{propertyNames.map((name, index) => (
								<th key={index} scope="col">
									{name}
								</th>
							))}
						</tr>
					</thead>
					<tbody>
						<tr>
							<td rowSpan={2} valign="top">
								.{cssClass}
							</td>
							<td rowSpan={2} valign="top">
								{sizeName}
							</td>
							{sizeValues.map((_, index) => (
								<td key={index}>
									{sizeValues[index]['size']}/{sizeValues[index]['line-height']}
								</td>
							))}
							{propertyValues.map((value, index) => {
								// just render first font family definition, not fallbacks
								if (Array.isArray(value)) {
									value = value[0];
								}

								return <td key={index}>{value}</td>;
							})}
						</tr>
						<tr>
							{sizeValues.map((_, index) => (
								<td key={index}>
									{pixelRepresentation(sizeValues[index]['size'])}/
									{pixelRepresentation(sizeValues[index]['line-height'])}
								</td>
							))}
						</tr>
					</tbody>
				</table>
			)}
		</div>
	);
};
