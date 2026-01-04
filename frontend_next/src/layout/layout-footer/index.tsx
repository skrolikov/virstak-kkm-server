import { usePreferencesStore } from "#src/store/preferences";
import { cn } from "#src/utils/cn";

interface LayoutFooterProps {
	className?: string
}
export default function LayoutFooter({ className }: LayoutFooterProps) {
	const {
		enableFooter,
		companyName,
		companyWebsite,
		copyrightDate,
		ICPNumber,
		ICPLink,
	} = usePreferencesStore();
	if (!enableFooter)
		return null;

	return (
		<footer
			className={cn(
				"flex flex-wrap justify-center items-center h-10 text-xs shrink-0 md:text-sm text-colorTextSecondary",
				className,
			)}
		>
			{
				ICPNumber
					? (
						<span>
							<a href={ICPLink} rel="noreferrer noopener" target="_blank">{ICPNumber}</a>
							&nbsp;
						</span>
					)
					: null
			}
			Copyright &copy;&nbsp;
			{copyrightDate}
			{copyrightDate ? <>&nbsp;</> : ""}
			{
				companyName
					? (
						<span>
								{companyName}
						</span>
					)
					: null
			}
		</footer>
	);
}
