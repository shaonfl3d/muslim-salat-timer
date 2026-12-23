# Muslim Salat Timer

বাংলাদেশের সময় অনুযায়ী নামাজের সময় ও রিমাইন্ডার অ্যাপ (Windows, Rust)।
<img width="488" height="809" alt="image" src="https://github.com/user-attachments/assets/c0f6597b-fc2b-4366-b4f0-e3f929c83a56" />
<img width="481" height="867" alt="image" src="https://github.com/user-attachments/assets/1e6f3824-ec1b-4ce6-a568-42d4cd5a6c75" />
<img width="487" height="639" alt="image" src="https://github.com/user-attachments/assets/627a56d3-b575-4634-9383-e43afdda7963" />


## ফিচার
- ৬৪ জেলার ৫ ওয়াক্তের সময়, সম্পূর্ণ অফলাইন
- মসজিদের নিজস্ব সময় ও জুমার সময় যোগ করা যায়
- সময় হলে পুরো স্ক্রিন জুড়ে পপ-আপ (আয়াত/হাদিস সহ), ৫ মিনিট পরে মনে করানোর অপশন
- নামাজের আগে ছোট রিমাইন্ডার
- বাংলা ও হিজরি তারিখ (অ্যাপ ও উইজেটে); হিজরি তারিখ চাঁদ দেখা অনুযায়ী ±২ দিন মেলানো যায়
- সিস্টেম ট্রে: আইকনেই বাকি সময় (25 = ২৫ মিনিট, 3h = ৩ ঘণ্টা)
- ডেস্কটপ উইজেট ও ছোট বার
- পিসি চালুর সাথে অটো-স্টার্ট

## ব্যবহার
- মূল উইন্ডো বন্ধ করলেও অ্যাপ ট্রেতে চলে। পুরো বন্ধ করতে ট্রে আইকনে রাইট-ক্লিক → Exit।
- নিজের আযানের শব্দ দিতে চাইলে `azan.wav` ফাইলটি `.exe`-এর পাশে রাখুন।
- সেটিংস থাকে `%APPDATA%\MuslimSalatTimer\settings.json` ফাইলে।

## সময় হিসাব
Karachi পদ্ধতি (ফজর ১৮°, এশা ১৮°), আসর ডিফল্ট হানাফি। স্থানীয় ক্যালেন্ডারের সাথে
কয়েক মিনিট পার্থক্য হতে পারে; সে ক্ষেত্রে মসজিদের সময় বসিয়ে দিন।

## বিল্ড
GitHub-এ push করলে **Actions** ট্যাবে `.exe` তৈরি হয়। নিজের পিসিতে: `cargo build --release`

## ক্রেডিট
Developed by **Azizul Haque Shaon**।
ফন্ট: Noto Sans Bengali, Noto Naskh Arabic (SIL Open Font License)।

## লাইসেন্স
GPL-3.0 (`LICENSE` ফাইল দেখুন)।
