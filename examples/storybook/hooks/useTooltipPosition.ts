import { useState, useEffect } from 'react';

import { Direction } from '@/Tooltip';

type Ref = React.MutableRefObject<HTMLElement | null>;

export const useTooltipPosition = (
	refObjRelElement: Ref,
	refObjTooltip: Ref,
	isActive: boolean,
	direction: Direction,
	margin: number
) => {
	const emptyObj = {
		x: 0,
		y: 0,
		width: 0,
		height: 0,
	};
	const [posElement, setPosElement] = useState(emptyObj);
	const [posTooltip, setPosTooltip] = useState(emptyObj);

	useEffect(() => {
		const element = refObjRelElement && refObjRelElement.current && refObjRelElement.current;

		if (element) {
			const rect = element.getBoundingClientRect();
			const { x, y, width, height } = rect;

			setPosElement((prev) => {
				return {
					...prev,
					...{
						x,
						y,
						height,
						width,
					},
				};
			});
		}
	}, [refObjRelElement]);

	useEffect(() => {
		if (isActive) {
			const element = refObjTooltip && refObjTooltip.current && refObjTooltip.current;

			if (element) {
				const rect = element.getBoundingClientRect();
				const { width, height } = rect;

				const formular = {
					up: {
						x: posElement.x + posElement.width / 2 - width / 2,
						y: posElement.y - height - margin,
					},
					down: {
						x: posElement.x + posElement.width / 2 - width / 2,
						y: posElement.y + posElement.height + margin,
					},
					right: {
						x: posElement.x + posElement.width + margin,
						y: posElement.y + posElement.height / 2 - height / 2,
					},
					left: {
						x: posElement.x - margin - width,
						y: posElement.y + posElement.height / 2 - height / 2,
					},
				};

				const getPosition = (direction: Direction) => {
					return formular[direction];
				};

				setPosTooltip((prev) => {
					return {
						...prev,
						...{
							height,
							width,
						},
						...getPosition(direction),
					};
				});
			}
		}
	}, [direction, isActive, margin, posElement, refObjTooltip]);

	return {
		flipped: false,
		position: posTooltip,
	};
};
