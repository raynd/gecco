import { useState, useEffect } from 'react';
import { Direction } from '@/Tooltip';

type Ref = React.MutableRefObject<HTMLElement | null>;

export const useTooltip = (refObjRelElement: Ref, refObjTooltip: Ref, direction: Direction, margin: number) => {
	const [isActive, setIsActive] = useState(false);

	useEffect(() => {
		const element = refObjRelElement && refObjRelElement.current && refObjRelElement.current;

		if (element) {
			const handleMouseOver = () => setIsActive(true);
			const handleMouseOut = (e: MouseEvent) => {
				switch (direction) {
					case 'up':
						if (
							(e.target === element && e.clientY + 2 > element.offsetTop + element.offsetHeight) ||
							(e.target === element && e.clientX + 2 > element.offsetLeft + element.offsetWidth) ||
							(e.target === element && e.clientX + 2 < element.offsetLeft)
						) {
							setIsActive(false);
						}
						break;
					case 'down':
						if (e.target === element && e.clientY + 2 < element.offsetTop + element.offsetHeight) {
							setIsActive(false);
						}
						break;
					case 'right':
						if (e.target === element && e.clientX + 2 < element.offsetLeft + element.offsetWidth - margin) {
							setIsActive(false);
						}
						break;
					case 'left':
						if (e.target === element && e.clientX + 2 > element.offsetLeft + margin) {
							setIsActive(false);
						}
						break;
					default:
						if (e.target === element && e.clientY + 2 > element.offsetTop + element.offsetWidth) {
							setIsActive(false);
						}
						break;
				}
			};

			element.addEventListener('mouseover', handleMouseOver);
			element.addEventListener('mouseout', handleMouseOut);

			return function cleanup() {
				element.removeEventListener('mouseover', handleMouseOver);
				element.removeEventListener('mouseout', handleMouseOut);
			};
		}
	}, [refObjRelElement, refObjTooltip, direction, margin]);

	useEffect(() => {
		const element = refObjTooltip && refObjTooltip.current && refObjTooltip.current;
		const handleMouseOut = () => setIsActive(false);

		if (element) {
			element.addEventListener('mouseout', handleMouseOut);

			return function cleanup() {
				element.removeEventListener('mouseout', handleMouseOut);
			};
		}
	}, [refObjTooltip, isActive, setIsActive]);

	return { isActive };
};
