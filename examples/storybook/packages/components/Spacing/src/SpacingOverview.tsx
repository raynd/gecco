import { SpacePane } from './SubComponents/SpacePane';

import { container, grid, spacingName, propertiesTable, tile } from './spacing-overview.module.scss';

const bgColors = [
	'#FFA7BC',
	'#FFBCA7',
	'#FFD8C2',
	'#F5F1CD',
	'#CDF5D1',
	'#CDF3F5',
	'#CDCFF5',
	'#F5CDEA',
	'#F5CDCD',
	'#FFEBDF',
];

export const SpacingOverview = ({ data }): JSX.Element => {
	return (
		<div className={container}>
			{Object.keys(data).map((spacings, i) => {
				return (
					<div>
						<h3 className={spacingName}>
							<span>Name </span>
							{spacings}
						</h3>
						<div className={grid}>
							{Object.keys(data[spacings])
								.reverse()
								.map((vps, k) => {
									const value = data[spacings][vps];

									return (
										<div className={tile}>
											<SpacePane bgColor={bgColors[i]} key={`${i}-${k}`} space={value} />
										</div>
									);
								})}
						</div>
						<table className={propertiesTable}>
							<caption>Spezifikation</caption>
							<thead>
								<tr>
									{Object.keys(data[spacings])
										.reverse()
										.map((vps, k) => (
											<th key={k} scope="col">
												{vps}
											</th>
										))}
								</tr>
							</thead>
							<tbody>
								<tr>
									{Object.keys(data[spacings])
										.reverse()
										.map((vps, k) => {
											const value = data[spacings][vps];
											return (
												<td key={k} rowSpan={2} valign="top">
													{value}
												</td>
											);
										})}
								</tr>
							</tbody>
						</table>
					</div>
				);
			})}
		</div>
	);
};
