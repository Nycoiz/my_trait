use std::fmt::Debug;
use::std::fmt::Display;
pub trait Summary
{
    fn summarize_author(&self)->String;

    // fn summarize(&self)->String
    // {
    //     String::from("(Read more...)")
    // }

    fn summerize(&self)->String
    {
        format!("Read more from {}",self.summarize_author())
    }
}

pub struct NewsArticle
{
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String
}

impl Summary for NewsArticle
{
    // fn summarize(&self)->String 
    // {
    //     format!("{}, by {} ({})",self.headline,self.author,self.location)
    // }

    fn summarize_author(&self)->String 
    {
        format!("@{}",self.author)
    }
}

pub struct Tweet
{
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool
}

impl Summary for Tweet 
{

    // fn summarize(&self)->String 
    // {
    //     format!("{} :{}",self.username,self.content)
    // }

    fn summarize_author(&self)->String 
    {
        format!("@{}",self.username)
    }
}

//item的类型实现了Summary这个trait
//使用impl trait语法
pub fn notify1(item1: impl Summary + Display,item2: impl Summary)
{
    println!("Breaking nws {} and {}",item1.summerize(),item2.summerize())
}
//使用trait bound语法
pub fn notify2<T: Summary + Display>(item1: T,item2: T)
{
    println!("Breaking news {} and {}",item1.summerize(),item2.summerize())
}
//使用where子句简化函数标签
pub fn notify3<T,U>(item1: T,item2: U)->String
where T: Summary + Display,
      U: Summary + Clone + Debug,
{
    format!("Breaking news {} and {}",item1.summerize(),item2.summerize())
}

//使用impl trait语法
//这个方法注释部分返回类型为NewsArticle或Tweet，编译器无法确定，故报错
pub fn notify4(s: &str/*flag: bool*/)-> impl Summary
{
    // if flag 
    // {
    //     NewsArticle
    //     {
    //         headline: String::from("Nycoiz win the final game"),
    //         location: String::from("Shannxi,Xi'an"),
    //         author: String::from("Mr.Tree"),
    //         content: String::from("Nycoiz beat Mr.Tree and become the most powerful people")
    //     }
    // }
    // else 
    // {
    //     Tweet
    //     {
    //         username: String::from(""),
    //         content: String::from(""),
    //         reply: false,
    //         retweet: false
    //     }
    // }

    NewsArticle
        {
            headline: String::from("Nycoiz win the final game"),
            location: String::from("Shannxi,Xi'an"),
            author: String::from("Mr.Tree"),
            content: String::from("Nycoiz beat Mr.Tree and become the most powerful people")
        }
}

struct Pair<T>
{
    x: T,
    y: T
}

impl<T> Pair<T>
{
    fn new(x: T,y: T)->Self
    {
        Self { x, y }
    }
}

impl<T: PartialOrd + Display> Pair<T>
{
    fn cmp_display(&self)
    {
        if self.x>=self.y
        {
            println!("The bigger one is x = {}",self.x)
        }
        else 
        {
            println!("The bigger one is y = {}",self.y)
        }
    }
}