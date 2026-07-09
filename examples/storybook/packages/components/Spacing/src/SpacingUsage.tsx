import { container, row } from './spacing-usage.module.scss';

import { SpaceVisualMargin, SpaceVisualPadding, SpaceVisualCustom } from './SubComponents';

export const SpacingUsage = ({ spaceClassName, type }: { spaceClassName: string; type: string }): JSX.Element => {
	return type === 'margin' ? (
		<div>
			<div className={container}>
				<div className={row}>
					<SpaceVisualMargin spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualMargin>
					<SpaceVisualMargin spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualMargin>
					<SpaceVisualMargin spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualMargin>
				</div>
			</div>
		</div>
	) : type === 'padding' ? (
		<div>
			<div className={container}>
				<div className={row}>
					<SpaceVisualPadding spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualPadding>
					<SpaceVisualPadding spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualPadding>
					<SpaceVisualPadding spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualPadding>
				</div>
			</div>
		</div>
	) : (
		<div>
			<div className={container}>
				<div className={row}>
					<SpaceVisualCustom spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualCustom>
					<SpaceVisualCustom spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualCustom>
					<SpaceVisualCustom spaceClassName={spaceClassName}>{spaceClassName}</SpaceVisualCustom>
				</div>
			</div>
		</div>
	);
};
