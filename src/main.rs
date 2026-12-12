use std::time::{Duration};

use reqwest::{Error, header::{HeaderMap, USER_AGENT}};
use scraper::{Html, Selector};
use tokio::{time::sleep};
use url::Url;

pub struct Book {
    title: String,
    cost: f64,
    rating: i32
}

pub async fn fetch_html(url: &str) -> Result<String, reqwest::Error> {
    let mut headers = HeaderMap::new();

    headers.insert(USER_AGENT, "cheese".parse().unwrap());

    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()?;

    client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

pub fn count_books(html: &str) -> usize {
    let document = Html::parse_document(html);
    let book_selector = Selector::parse("article.product_pod").unwrap();

    document.select(&book_selector).count()
}

pub fn extract_books(html: &str) -> Vec<Book> {
    
    
    let document = Html::parse_document(html);

    let book_selector = Selector::parse("article.product_pod").unwrap();
    let title_selector = Selector::parse("h3 a").unwrap();
    let cost_selector = Selector::parse("p.price_color").unwrap();
    let rating_selector = Selector::parse("p.star-rating").unwrap();

    

    document
        .select(&book_selector)
        .filter_map(|book| {
            let a = book.select(&title_selector).next()?.value().attr("title").unwrap_or("").trim().to_string();
            let b = book.select(&cost_selector).next()?.text().collect::<String>().trim().trim_start_matches("£").parse::<f64>().ok()?;
            let c = book.select(&rating_selector).next()?.value().classes().find(|&x| x != "star-rating").unwrap_or("");

            let rating = match c {
                "One" => 1,
                "Two" => 2,
                "Three" => 3,
                "Four" => 4,
                "Five" => 5,
                _ => return None
            };
            
            Some(Book {title: a, cost: b, rating: rating})
        })
        .collect()

    
}

pub fn extract_next_page(html: &str, current: &str) -> Option<String>{
    let document = Html::parse_document(html);

    let base = Url::parse(current).ok()?;

    let next_page_url = Selector::parse("li.next a").unwrap();
    Some(base.join(document.select(&next_page_url).next()?.value().attr("href")?.trim()).ok()?.to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut all_books = Vec::new();
    let mut current_url = ("https://books.toscrape.com/catalogue/page-1.html").to_string();
    
    loop {
        let html = fetch_html(&current_url).await?;

        sleep(Duration::from_secs(1)).await;
        
        let books = extract_books(&html);

        for(i, book) in books.iter().take(5).enumerate() {
            println!("{}. {}, {} Star(s), Costs: {}", i+1, book.title, book.rating, book.cost);
        }
        all_books.extend(books);
        
        current_url = match extract_next_page(&html, &current_url){
            Some(url) => url,
            None => break
        };
    }

    println!("Found {} books on the page", all_books.len());
    all_books.sort_by(|a, b| b.rating.cmp(&a.rating).then_with(|| a.cost.total_cmp(&b.cost)));
    
    for (i, book) in all_books.iter().take(5).enumerate() {
        println!("{}. Title: {}, Rating: {} Stars, Cost: {}", i+1, book.title, book.rating, book.cost);
    }

    Ok(())
}