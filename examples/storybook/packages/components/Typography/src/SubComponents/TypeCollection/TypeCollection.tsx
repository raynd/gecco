import { useState } from 'react';

import { Typeface } from '../Typeface';
import { storyHeader } from './typecollection.module.scss';

type TypeSizes = {
	[key: string]: {
		size: string;
		[key: string]: string;
	};
};

type TypeFaces = {
	[key: string]: {
		cssClass: string;
		size: string;
		properties: { [key: string]: string };
	};
};

interface TypefaceCollectionProps {
	data: {
		typeSizes: TypeSizes[];
		typeFaces: TypeFaces[];
	};
}

export const TypeCollection = ({ data }: TypefaceCollectionProps) => {
	const [legendIsShown, setLegendeIsShown] = useState(true);

	const typeFaces = Object.values(data.typeFaces);
	const typeSizes = data.typeSizes;

	return (
		<>
			<div className={storyHeader}>
				<button onClick={() => setLegendeIsShown((prev) => !prev)}>
					{legendIsShown ? 'Hide Specifications' : 'Show Specifications'}
				</button>
			</div>
			<div>
				{typeFaces.map((typeface, index) => {
					const name: string = Object.keys(typeface)[0];
					const { cssClass, size: sizeName, properties } = typeface[name];

					const sizes: TypeSizes = typeSizes[sizeName];

					return (
						<Typeface
							legendIsShown={legendIsShown}
							key={index}
							name={name}
							properties={properties}
							sizeName={sizeName}
							sizes={sizes}
							cssClass={cssClass}
						/>
					);
				})}
			</div>
		</>
	);
};
