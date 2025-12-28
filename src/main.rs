// アラン分散を計算する
//
// 平均化区間のデータサンプル数mは計測データの範囲を超えなければどう取っても良い．
// ただ，1サンプルづつ増やしたらきりがないので基本的には2のべき乗で増やしていく．
//
// $ RUSTFLAGS='-C target-cpu=native -C opt-level=3' cargo run --release && python3 plot.py

// 計測データとアラン偏差（アラン分散の0.5乗）の単位は同じになる．
// ジャイロセンサのアラン偏差グラフは縦軸を[deg/h]に取ることが多い．

// 最初からアラン分散を求めているから計算が重いしオーバーフローするのでは。
// アラン偏差を計算する関数として実装して、二乗したほうがいい気がする。

use std::ops;
use std::fs::{self, File};
use std::io::{Write, BufWriter};

/// サンプリング間隔 [s]
const DT: f64 = 0.0025;

fn main() {
    let data = read_csv("./test_data/gyr1.csv");  // 計測データ
    
    let mut result = BufWriter::new(File::create("./result.csv").unwrap());
    result.write(b"tau[s],ADEV,MDEV\n").unwrap();  // ヘッダー

    // 各軸あたりで計算したいので配列に入れ直す．
    let mut vals = Vec::new();
    for i in 0..data.len() {
        vals.push(data[i][0]);
    }

    println!("N = {}", vals.len());
    for m in m_generator_half(vals.len()) {
        let tau = m as f64 * DT;
        let adev = avar(&vals, m).sqrt();
        let mdev = mvar(&vals, m).sqrt();

        println!("m: {}", m);

        // ファイルに保存
        result.write(format!("{},{},{}\n", tau, adev, mdev).as_bytes()).unwrap();
    }
}

/// 実験データを読み込んで，各サンプル時刻における計測値をまとめたベクトルとして返す．
fn read_csv(path: &str) -> Vec<Vec<f64>> {
    let txt = fs::read_to_string(path).unwrap();

    let mut samples: Vec<Vec<f64>> = Vec::new();
    for line in txt.lines().skip(1) {  // ヘッダを読み飛ばす
        let mut tmp = Vec::new();
        for row in line.split(',').skip(1) {  // 時刻は飛ばす
            tmp.push( row.parse().unwrap() );  // 文字列から数値型に変換
        }
        samples.push(tmp);
    }

    samples
}

// mを2のべき乗で増やしていく方法もある（というかそっちのほうが一般的？）が，
// データ総数が2のべき乗で無い場合は計測数に対して無駄が大きくなりやすい。
// ただし，データ総数が異なる複数のデータを比べる場合はmを2のべき乗で取ったほうが
// 比較しやすい．
// 
/// 各平均化区間に含まれるサンプル数をまとめた数列を返す．
/// 
/// 総サンプル数を徐々に2分割して平均化区間を増やしていく．
/// 
/// * n: 試験データの総サンプル数
#[allow(dead_code)]
fn m_generator_half(n: usize) -> Vec<usize> {
    assert!(n >= 2);

    let mut m_seq = Vec::new();
    for i in (1..=( n.ilog2() )).rev() {
        m_seq.push(n >> i);  // == n / 2^i
    }

    m_seq
}

// m_generator_halfと_pow2でアラン分散の計算結果まで変わるのはどういうことだ？
// 多少変わるのはわかるが、ADEVとMDEVの上下関係まで変わってしまっている
// MVARがどこまで先を見れるかという違い？2のべき乗で増やしたほうがデータ数の余裕は多い
// halfでmを多く取ったとしても修正アラン分散はそこまで計算できないのであまりメリットは無いかも

/// 各平均化区間に含まれるサンプル数をまとめた数列を返す．
/// 
/// 平均化区間のサンプル数を2のべき乗で増やしていく．
/// 
/// * n: 試験データの総サンプル数
#[allow(dead_code)]
fn m_generator_pow2(n: usize) -> Vec<usize> {
    assert!(n >= 2);

    let mut m_seq = Vec::new();
    for i in 0..=( (n / 2).ilog2() ) {
        m_seq.push(1 << i);  // 2^i
    }

    m_seq
}

fn squared<T>(x: T) -> T
where T: ops::Mul<Output = T> + Copy {
    x * x
}

/// Allan Variance
/// 
/// * vals: 計測データを格納した配列
/// * m: 平均化区間のサンプル数 (1 <= m <= vals.len()/2)
fn avar(vals: &Vec<f64>, m: usize) -> f64 {
    assert!(m <= vals.len() / 2, "`m` is too large for the number of measured data!");

    let mean_sections = vals.len() / m;  // 平均化区間数

    let mut var = 0.0;
    for k in 0..(mean_sections - 1) {
        // 各平均化区間の平均値を求める
        let mut a = 0.0;
        let mut b = 0.0;
        for i in 0..m {
            a += vals[m*k+ m + i];
            b += vals[m*k + i];
        }
        var += squared(a - b);
    }

    // オーバーフローせずに計算できるのは m<=2147483648(= (2^64)^{1/2} / 2) のとき
    var / (2 * (mean_sections - 1) * squared(m)) as f64
}

/// Modified Allan Variance
/// 
/// 修正アラン分散では白色雑音とフリッカー雑音を区別できるらしい．
/// 
/// * vals: 計測データを格納した配列
/// * m: 平均化区間のサンプル数 (1 <= m <= vals.len()/2)
fn mvar(vals: &Vec<f64>, m: usize) -> f64 {
    assert!(m <= vals.len() / 2, "`m` is too large for the number of measured data!");

    let mean_sections = vals.len() / m;  // 平均化区間数
    let m_inv = (m as f64).recip();

    let mut var = 0.0;
    for k in 0..(mean_sections - 2) {
        // 平均化区間を1サンプルづつスライドさせていく
        let mut tmp = 0.0;
        for j in 0..m {
            // 各平均化区間の平均値を求める
            let mut a = 0.0;
            let mut b = 0.0;
            let offset = m*k + j;
            for i in 0..m {
                a += vals[offset + m + i];
                b += vals[offset + i];
            }
            tmp += (a - b) * m_inv;
        }
        var += squared(tmp * m_inv);
    }

    // mの除算を一箇所にまとめるとm^4になってオーバーフローする
    // m<= 32768 (= (2^64)^{1/4} / 2 )の場合にはm^4でも計算可能．
    var / (2 * (mean_sections - 2)) as f64
}
