use pdf_extract;
use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <pdf file> <optional output default:output.txt>", args[0]);
        std::process::exit(1);
    } 
    
    let pdf_path = &args[1];
    let mut txt_path = "output.txt";
    if args.len() == 3 {
    txt_path = &args[2];
    }



    // Read the PDF file into a byte vector
    let bytes = match fs::read(pdf_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error reading PDF file: {}", e);
            return;
        }
    };

    // Extract text from the PDF
    match pdf_extract::extract_text_from_mem(&bytes) {
        Ok(text) => {
            println!("Extracted text:\n{}", text);
            fs::write(txt_path, text);
        }
        Err(e) => {
            eprintln!("Error extracting text from PDF: {}", e);
        }
    }

    // Example of extracting text page by page
    match pdf_extract::extract_text_from_mem_by_pages(&bytes) {
        Ok(pages_text) => {
            for (i, page_content) in pages_text.iter().enumerate() {
                println!("\n--- Page {} ---\n{}", i + 1, page_content);
            }
        }
        Err(e) => {
            eprintln!("Error extracting text by pages: {}", e);
        }
    }
}
