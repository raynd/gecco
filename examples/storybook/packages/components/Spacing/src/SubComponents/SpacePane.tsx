// import {  } from './spacings.module.scss';

interface SpacePaneProps {
	space: string;
	bgColor: string;
}

export const SpacePane = ({ space, bgColor }: SpacePaneProps): JSX.Element => {
	return (
		<span
			style={{
				width: space,
				height: space,
				margin: 0,
				display: 'block',
				background: bgColor,
			}}
		></span>
	);
};
