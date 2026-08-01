#[derive(Debug)]
enum ErroDeNumero {
    NegativoNaoAceito,
    MenorQueDois
}

fn fib_recursivo(n: i64) -> Result<u64, ErroDeNumero> {
    if n < 0 { return Err(ErroDeNumero::NegativoNaoAceito); }
    if n < 2 { return Ok(n as u64); }
    return Ok(fib_recursivo(n - 1).unwrap() + fib_recursivo(n - 2).unwrap());
}

fn fib_linear(n: i64) -> Result<u64, ErroDeNumero> {
    if n < 0 { return Err(ErroDeNumero::NegativoNaoAceito); }
    let mut a = 0;
    let mut b = 1;

    for _ in 0..n {
        let tmp = b;
        b = a;
        a = tmp + b;
    }

    return Ok(a);
}

fn p_recursivo(n: i64) -> Result<Vec<u64>, ErroDeNumero> {
    if n < 2 { return Err(ErroDeNumero::MenorQueDois) }
    if n == 2 { return Ok(vec![2]) }

    let mut primos_encontrados = p_recursivo(n - 1).unwrap();
    if !primos_encontrados.iter().any(|&x| (n as u64) % x == 0) {primos_encontrados.push(n as u64); }

    return Ok(primos_encontrados);
}

fn p_linear(n: i64) -> Result<Vec<u64>, ErroDeNumero> {
    if n < 2 { return Err(ErroDeNumero::MenorQueDois) }

    let mut primos_encontrados = vec![];

    for i in 2..(n + 1) {
        if !primos_encontrados.iter().any(|&x| (i as u64) % x == 0) {primos_encontrados.push(i as u64); }
    }

    return Ok(primos_encontrados);
}

fn main() {
    for i in 0..11 {
        println!("fib_recursivo({i}) = {}", fib_recursivo(i).unwrap());
    }
    for i in 0..11 {
        println!("fib_linear({i}) = {}", fib_linear(i).unwrap());
    }

    for i in 2..11 {
        println!("p_recursivo({i}) = {:?}", p_recursivo(i).unwrap());
    }
    for i in 2..11 {
        println!("p_linear({i}) = {:?}", p_linear(i).unwrap());
    }

    match fib_recursivo(-1) {
        Err(ErroDeNumero::NegativoNaoAceito) => println!("Erro de numero negativo ok!"),
        Err(_) => unreachable!("Erro estranho percebido"),
        Ok(_) => unreachable!("Erro de negativo não percebido")
    }
    match fib_linear(-1) {
        Err(ErroDeNumero::NegativoNaoAceito) => println!("Erro de numero negativo ok!"),
        Err(_) => unreachable!("Erro estranho percebido"),
        Ok(_) => unreachable!("Erro de negativo não percebido")
    }

    match p_recursivo(1) {
        Err(ErroDeNumero::MenorQueDois) => println!("Erro de numero menor que dois ok!"),
        Err(_) => unreachable!("Erro estranho percebido"),
        Ok(_) => unreachable!("Erro de numero menor que dois não percebido")
    }
    match p_linear(1) {
        Err(ErroDeNumero::MenorQueDois) => println!("Erro de numero menor que dois ok!"),
        Err(_) => unreachable!("Erro estranho percebido"),
        Ok(_) => unreachable!("Erro de numero menor que dois não percebido")
    }
}