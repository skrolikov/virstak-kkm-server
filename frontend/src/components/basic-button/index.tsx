import type { ButtonProps } from "antd";
import type { ReactNode } from "react";
import { Button } from "antd";
import { forwardRef } from "react";

interface BasicButtonProps extends ButtonProps {
	children?: ReactNode
}

export const BasicButton = forwardRef<HTMLAnchorElement | HTMLButtonElement, BasicButtonProps>((props, ref) => {
	const { children, ...restProps } = props;

	// 清除自定义属性
	const antdButtonProps: Partial<BasicButtonProps> = { ...restProps };

	return (
		<Button
			ref={ref}
			type="primary"
			{...antdButtonProps}
		>
			{children}
		</Button>
	);
});

BasicButton.displayName = "BasicButton";
