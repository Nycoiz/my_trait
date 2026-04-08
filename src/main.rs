/*
提取函数消除重复代码
*/

/*
泛型数据类型
用于提高代码的复用能力
泛型是具体数据类型或者其他属性的抽象的代替
编写的代码不是最终的代码，而是一种“模板”，里面有很多占位符
编译器编译时会自动识别并将占位符替代为其他具体的类型，即单态化
例如fn lagest<T>(list:&[T])->T这个函数中的“T”即为占位符
T叫做泛型的类型参数
*/

/*
函数定义中的泛型
要将类型参数放在函数签名里，用于指定函数参数和返回类型
*/

/*
struct定义中的泛型
可以使用多个泛型的类型参数
但是类型参数过多导致代码可读性低，需要重组为多个更小的单元
*/

/*
enum定义中的泛型
让枚举的变体持有泛型的数据类型
例如option<T>,result<T>
*/

/*
方法定义中的泛型
为struct或enum实现方法时可以在定义中使用泛型
将类型参数T放在impl关键字后表示针对类型T实现方法
要针对特定类型实现方法时无需在impl关键字后声明，直接impl Option<该类型>即可
struct中的参数类型T和方法中的参数类型T不一定要相同
*/

/*
Trait
trait告诉编译器，某种类型具有哪些并且可以与其他类型共享的功能
trait抽象的定义了共享行为
trait bounds：泛型类型参数指定为实现了特定类型的类型
trait类似于其他语言的接口interface，但是有区别
*/

/*
trait的定义：将方法签名定义在一起，来定义实现某种功能所必需的一组行为
使用trait关键字
trait内部只有方法签名，没有具体实现
     可以有多个方法，每个方法占一行，以;结尾
实现该trait的类型必须提供具体的方法的实现
*/

/*
在类型上定义trait
与为类型实现方法类似
impl trait名 for 类型名
{

}
在impl块内，需要对trait的方法签名进行具体的实现，注意是“需要”而不是“必须”
*/

/*
在某个类型上实现trait的条件
这个类型或者trait必须是在本地crate里定义的
无法为外部类型来实现外部trait
这个限制是程序属性的一部分（即一致性）
即为孤儿原则：之所以这样命名是因为父类型不存在
此规则确保他人的代码不能破坏我的代码，反之亦然
没有这个规则，两个crate可以为同一个类型实现同一个trait，rustc就不知道该使用哪个实现了
*/

/*
默认实现
有些时候，为trait里的某些或所有方法提供默认实现是很有必要的
可以让我们无需为每个类型的实现都提供自定义的实现
可以针对某些特定的类型实现trait里面的方法
当我们为某个特定类型实现trait时，可以选择保留或者重载某个方法的默认实现
默认实现的方法可以调用trait里的其他方法，即使这些方法没有默认实现
无法从方法的重载实现里调用方法的默认实现
*/

/*
trait作为参数
impl trait语法，适用于简单情况，即 数据名: impl trait名
trait bound语法，适用于复杂情况
    impl trait语法是trait bound的一个语法糖
使用+指定多个trait bound
当方法标签的trait bound过多时，方法不直观，可以使用where子句来简化trait bound使方法更加直观
    在方法签名后，即返回值后指定where子句
*/

/*
trait作为返回类型
impl trait语法,使用时要注意，返回的类型只能时某一个具体的类型，否则报错
    即，必须返回一个确定的类型
trait bound语法
*/

/*
使用trait bound有条件的实现方法
在使用泛型类型参数的impl块上使用trait bound可以有条件的为实现了特定的trait的类型来实现方法
也可以为实现了其他trait的任意类型有条件的实现某个trait
为满足trait bound的所有类型上实现trait叫覆盖实现（blanket implementations）
例如string.rs的库中有这样一个方法
    impl<T: fmt::Display + ?Sized> ToString for T
    {
        default fn to_string(&self)->String
        {
            ...
        }
    }
这个方法使对满足Display + ?Sized的类型都实现了ToString这个trait
*/

struct point<T,U>
{
    x: T,
    y: U
}

impl<T,U> point<T,U>
{
    fn mixup<V,W>(self,other: point<V,W>)->point<T,W>
    {
        point
        {
            x: self.x,
            y: other.y
        }
    }
}

impl<T,U> point<T,U>
{
    fn x(&self)->&T
    {
        &self.x
    }
}

//xx的方法只在T的类型为i32时才有效
impl point<i32,i32>
{
    fn xx(&self)->&i32
    {
        &self.x
    }
}

enum Option<T>
{
    Some(T),
    None
}

enum Result<T,U>
{
    Ok(T),
    Err(U)
}

fn lagest<T: PartialOrd + Copy>(list: &[T])->T
{
    let mut lagest=list[0];
    for &iteam in list.iter()
    {
        if iteam>lagest
        {
            lagest=iteam;
        }
    };
    lagest
}

fn lagest_str<T: PartialOrd + Clone>(list: &[T])->T
{
    let mut lagest=list[0].clone();
    for iteam in list.iter()
    {
        if iteam>&lagest
        {
            lagest=iteam.clone();
        }
    };
    lagest
}

use my_trait::{Tweet,NewsArticle,Summary};
fn main() 
{
    let number_list=vec![30,55,7,101,98,55];
    let char_list=vec!['a','b','c','f','e','z'];
    let str_list=vec![String::from("world"),String::from("hello"),String::from("Nycoiz")];

    let result1=lagest(&number_list);
    let result2=lagest(&char_list);
    let result3=lagest_str(&str_list);

    println!("The lagest one is {:?}",result1);
    println!("The lagest one is {:?}",result2);
    println!("The lagest one is {:?}",result3);


    let integrate=point{x:5,y:1.0};

    let tweet=Tweet
    {
        username: String::from("Nycoiz"),
        content: String::from("Mr.Tree is so handsome"),
        reply: false,
        retweet: false
    };
    //println!("One new tweet {}",tweet.summarize());
    println!("{}",tweet.summarize_author());

    let newsarticle=NewsArticle
    {
        headline: String::from("震惊！这究竟是人性的泯灭还是道德的沦丧"),
        location: String::from("China,Shannxi,Xi'an"),
        author: String::from("Nycoiz"),
        content: String::from("余沐辉竟然做出这事，这究竟是人性的泯灭还是道德的沦丧")
    };
    println!("{}",newsarticle.summarize_author());

    let a=3;
    let b=a.to_string();
    println!("b is {}",b);
}