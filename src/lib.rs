//  不足しているデバッグ実装、rust2018の慣用句、不足しているドキュメントに警告を出すもの
//!
// #![warn(missing_debug_implementations, rust_2018_idioms, missing_docs)]

#[derive(Debug)]
pub struct StrSplit<'haystack, D> {
    remainder: Option<&'haystack str>,
    delimiter: D,
}

// strと&strとStringの違い
// str -> [char]
// 参照の背後にないスライスにはサイズがないのと同じように、これにはサイズがありません。単なる文字列の集まり、文字のシーケンスです。
// そのシーケンスの長さはわかりませんが、文字のシーケンスであることだけはわかります。
// &str -> &[char]
// 通常、charへの参照が表示されるのと同じように、strはstrへの参照のコンテキストで表示されます。
// これは浅いポインターでも狭いポインターでもない、ファットポインターであるということの参照です。
// そして、ファットポインターは、文字列の先頭（この場合はスライスの先頭）へのポインターと、文字列の長さ（スライスの長さ）の朗報を格納します。
// これは、文字列がどこから始まり、どのくらい長いかを記憶するものです。
// スライスへの参照も同様です。
// String -> Vec<char>
// Stringは少し違っていて、文字列は文字のベクトルと同等になります。
// まず、文字列はヒープに割り当てられます。
// この参照は任意の場所を指すことができます。
// スタック上にあるもの、ヒープ上にあるもの、静的メモリ内にあるものを指す可能性があります。
// それは単なる文字のシーケンスへのポインターです。
// ただし、文字列はヒープに割り当てられ、動的に拡張および縮小できるという特性があります。
// これは、ベクターと同様に、ヒープに割り当てられたものです。
// 縮んだり、大きくなったりします。
// 
// String -> &str (cheap -- AsRef)
// 文字列がある場合、文字列がどこから始まるかは明らかに文字列によってわかっているので、strの参照に移動できます。
// これは、メモリ内での文字列としての表現です。
// したがって、Stringからstrへの移行は簡単です。
// 実際、これがStringがref strとして実装される理由です。
// なぜなら、Stringがあり、Stringへの参照がある場合、strへの参照を簡単に取得できるからです。
// &str -> String (expensive -- memcpy)
// これを使用して文字列に移動する場合、この参照がどこを指しているかわかりません。
// したがって、文字列を作成する唯一の方法は、ヒープ割り当てを行なってから全ての文字をコピーすることです。

impl<'haystack, D> StrSplit<'haystack, D> {
    // ここでのSelfは、入力ブロックの名前を参照する特殊な型の一種
    // StrSplitとも記述できるが、後で型の名前を変更する場合に、メソッドなどの戻り値の方を全て変更する必要がなくなるため、Selfを使用すると便利
    pub fn new(haystack: &'haystack str, delimiter: D) -> Self {
        Self {
            remainder: Some(haystack),
            delimiter,
        }
    }
}

pub trait Delimiter {
  fn find_next(&self, s: &str) -> Option<(usize, usize)>;
}

// イテレータ特性を使用すると、for part in のような操作を実行できる
impl<'haystack,D> Iterator for StrSplit<'haystack, D> 
where 
  D:Delimiter,
{
    type Item = &'haystack str;
    // selfへの変更可能な参照を受け取り、オプションの項目を返すnext関数
    fn next(&mut self) -> Option<Self::Item> {
        let remainder = self.remainder.as_mut()?;
        if let Some((delim_start, delim_end)) = self.delimiter.find_next(remainder) {
            let until_delimiter = &remainder[..delim_start];
            // 左辺の型は&mut &'a str、右辺の型は&'a strとなるため同じ方ではないため、逆参照を行う
            *remainder = &remainder[delim_end..];
            Some(until_delimiter)
        } else {
            self.remainder.take()
        }
    }
}

impl Delimiter for &str {
  fn find_next(&self, s: &str) -> Option<(usize, usize)> {
      s.find(self).map(|start| (start, start + self.len()))
  }
}

impl Delimiter for char {
  fn find_next(&self, s: &str) -> Option<(usize, usize)> {
    s.char_indices().find(|(_, c)| c == self).map(|(start, _)| (start, start + self.len_utf8()))
  }
}

pub fn until_char(s: &str, c: char) -> &'_ str {
  // let delim = format!("{}", c);
    StrSplit::new(s, c)
        .next()
        .expect("StrSplit gives at one result")
}

#[test]
fn until_char_test() {
    assert_eq!(until_char("hello world", 'o'), "hell")
}

#[test]
fn it_works() {
    let haystack = "a b c d e";
    let letters: Vec<_> = StrSplit::new(haystack, " ").collect();
    // assert_eqはより適切なエラーが得られる？
    assert_eq!(letters, vec!["a", "b", "c", "d", "e"]);
}

#[test]
fn tail() {
    let haystack = "a b c d ";
    let letters: Vec<_> = StrSplit::new(haystack, " ").collect();
    // assert_eqはより適切なエラーが得られる？
    assert_eq!(letters, vec!["a", "b", "c", "d", ""]);
}

#[test]
fn empty_tail() {
    let haystack = "a b c d ";
    let letters: Vec<_> = StrSplit::new(haystack, " ").collect();
    // assert_eqはより適切なエラーが得られる？
    assert_eq!(letters, vec!["a", "b", "c", "d", ""]);
}
