{
	rows = {key = 'True; value = n; key = 'False; value = ({n = n - 1} fib)$ + ({n = n - 2} fib)$};
	fib = {r = @rows~key=({n, 2, 'lt}$)&#1};
	got = ({n = NNN} fib)$;
}
