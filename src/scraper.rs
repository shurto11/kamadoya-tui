use image::DynamicImage;
use scraper::{Html, Selector};
use std::io::Cursor;
use std::sync::mpsc;
use std::thread;

/// ASCIIアートの1文字分（文字+RGB色）
#[derive(Clone)]
pub struct ColoredChar {
    pub ch: char,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// 色付きASCIIアート（行×列のColoredChar）
pub type ColoredAsciiArt = Vec<Vec<ColoredChar>>;

#[derive(Clone)]
pub struct Product {
    pub name: String,
    pub price: u32,
    pub image_url: String,
    pub image: Option<DynamicImage>,
    pub ascii_art: Option<ColoredAsciiArt>,
}

pub fn fetch_products(url: &str) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
    let body = reqwest::blocking::get(url)?.text()?;
    let document = Html::parse_document(&body);

    // Menu items are <a> tags containing <img>, product name, and price
    let a_selector = Selector::parse("a[href*='/menu/']").unwrap();
    let img_selector = Selector::parse("img").unwrap();

    let mut products = Vec::new();

    for a_el in document.select(&a_selector) {
        let href = match a_el.value().attr("href") {
            Some(h) => h,
            None => continue,
        };

        // Skip category/navigation links (they don't have images)
        let img_el = match a_el.select(&img_selector).next() {
            Some(el) => el,
            None => continue,
        };

        let image_url = match img_el.value().attr("src") {
            Some(src) => src.to_string(),
            None => continue,
        };

        // Extract all text content from the <a> tag
        let text: String = a_el.text().collect::<Vec<_>>().join(" ");
        let text = text.trim().to_string();

        if text.is_empty() {
            continue;
        }

        // Parse product name and price from text
        // Format: "商品名 XXX円（税込）" or "商品名 X,XXX円（税込）"
        let (name, price) = parse_name_and_price(&text);

        if name.is_empty() || price == 0 {
            continue;
        }

        // Skip if this looks like the same link as the page itself
        if href == url || href.trim_end_matches('/') == url.trim_end_matches('/') {
            continue;
        }

        products.push(Product {
            name,
            price,
            image_url,
            image: None,
            ascii_art: None,
        });
    }

    Ok(products)
}

fn parse_name_and_price(text: &str) -> (String, u32) {
    // Find price pattern: number followed by 円
    // Handle comma-separated numbers like 1,320円
    if let Some(yen_pos) = text.find('円') {
        let before_yen = &text[..yen_pos];
        // Walk backwards to find the start of the number
        let mut num_start = before_yen.len();
        for (i, ch) in before_yen.char_indices().rev() {
            if ch.is_ascii_digit() || ch == ',' {
                num_start = i;
            } else if num_start < before_yen.len() {
                break;
            }
        }

        if num_start < before_yen.len() {
            let price_str = &before_yen[num_start..];
            let price_clean: String = price_str.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(price) = price_clean.parse::<u32>() {
                let name = before_yen[..num_start].trim().to_string();
                return (name, price);
            }
        }
    }

    (String::new(), 0)
}

pub fn download_image(url: &str) -> Option<DynamicImage> {
    let response = reqwest::blocking::get(url).ok()?;
    let bytes = response.bytes().ok()?;
    let img = image::load(Cursor::new(bytes.clone()), image::ImageFormat::Png)
        .or_else(|_| image::load(Cursor::new(&bytes), image::ImageFormat::Jpeg))
        .ok()?;
    Some(img)
}

pub fn load_product_images(products: &mut [Product]) {
    // 画像URLを集めて並列ダウンロード
    let urls: Vec<(usize, String)> = products
        .iter()
        .enumerate()
        .filter(|(_, p)| p.image.is_none())
        .map(|(i, p)| (i, p.image_url.clone()))
        .collect();

    let (tx, rx) = mpsc::channel();

    // スレッドで並列ダウンロード
    thread::scope(|s| {
        for (idx, url) in &urls {
            let tx = tx.clone();
            let idx = *idx;
            s.spawn(move || {
                let img = download_image(url);
                let art = img.as_ref().map(|i| image_to_ascii(i, 40, 15));
                let _ = tx.send((idx, img, art));
            });
        }
        drop(tx);
    });

    // 結果を反映
    for (idx, img, art) in rx {
        products[idx].image = img;
        products[idx].ascii_art = art;
    }
}

/// 画像を色付きASCIIアートに変換する
pub fn image_to_ascii(img: &DynamicImage, width: u32, height: u32) -> ColoredAsciiArt {
    const CHARS: &[u8] = b" .,:;+*?%S#@";

    let resized = img.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();

    let mut lines = Vec::with_capacity(height as usize);
    for y in 0..height {
        let mut row = Vec::with_capacity(width as usize);
        for x in 0..width {
            let pixel = rgba.get_pixel(x, y);
            let [r, g, b, _] = pixel.0;
            // 輝度で文字を選択
            let brightness = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as usize;
            let idx = brightness * (CHARS.len() - 1) / 255;
            row.push(ColoredChar {
                ch: CHARS[idx] as char,
                r,
                g,
                b,
            });
        }
        lines.push(row);
    }
    lines
}
