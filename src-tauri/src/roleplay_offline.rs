use crate::models::{
    ChatMessageRecord, RoleplayHint, RoleplaySessionSummary, RoleplayTurnInput,
    RoleplayTurnResponse, UsefulPhraseItem,
};

fn hint(en: &str, vi: &str) -> RoleplayHint {
    RoleplayHint {
        en: en.to_string(),
        vi: vi.to_string(),
    }
}

/// Checks simple grammar & natural phrasing improvements offline so learners get instant inline coaching.
pub fn analyze_utterance_coaching(
    text: &str,
    school_level: &str,
) -> (Option<String>, Option<String>, String) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return (
            None,
            None,
            "Hãy nói hoặc nhập một câu tiếng Anh để gia sư phản hồi nhé!".to_string(),
        );
    }

    let lower = trimmed.to_lowercase();
    let mut working = trimmed.to_string();
    let mut native_upgrade: Option<String> = None;
    let mut tips: Vec<String> = Vec::new();

    if lower.contains(" i ") || lower.starts_with("i ") || (lower.contains("i'm") && !trimmed.contains("I'm")) {
        if working.starts_with("i ") {
            working = format!("I {}", &working[2..]);
        }
        working = working
            .replace(" i ", " I ")
            .replace("i'm", "I'm")
            .replace("i am ", "I am ");
        tips.push("Nhớ viết hoa đại từ 'I' khi tự xưng mình nhé.".to_string());
    }

    if lower.contains("very like") {
        working = working
            .replace("very like", "really like")
            .replace("Very like", "Really like");
        native_upgrade = Some("I really enjoy it!".to_string());
        tips.push("Trong tiếng Anh không dùng 'very like'; hãy dùng 'really like' hoặc 'love'!".to_string());
    }

    if lower.contains("how many money") {
        working = "How much does it cost?".to_string();
        native_upgrade = Some("How much is this, please?".to_string());
        tips.push("Tiền ('money') không đếm được nên hỏi giá dùng 'How much' thay vì 'How many'.".to_string());
    } else if lower.contains("i want ") && school_level != "cap1" {
        native_upgrade = Some(
            working
                .replacen("I want ", "I'd like ", 1)
                .replacen("i want ", "I'd like ", 1),
        );
        tips.push("Mẹo giao tiếp lịch sự: dùng \"I'd like...\" hoặc \"Could I have...\" sẽ tự nhiên hơn \"I want\"!".to_string());
    } else if lower.contains("because ") && trimmed.split_whitespace().count() < 6 {
        native_upgrade = Some(format!(
            "{} because it is really meaningful to me.",
            working.trim_end_matches('.')
        ));
        tips.push("Tuyệt lắm! Thử kéo dài câu thêm một vế giải thích lý do với 'because' nhé.".to_string());
    }

    let corrected = if working != trimmed {
        Some(working)
    } else {
        None
    };

    if tips.is_empty() {
        if trimmed.split_whitespace().count() <= 3 {
            native_upgrade = match school_level {
                "cap1" => Some(format!("Yes! {} please!", trimmed.trim_end_matches(['.', '!']))),
                "cap2" => Some(format!("That sounds great! {}.", trimmed.trim_end_matches('.'))),
                _ => Some(format!("Certainly—{} in my view.", trimmed.trim_end_matches('.'))),
            };
            tips.push("Câu trả lời đúng ý rồi! Hãy thử nói thành câu trọn vẹn có chủ ngữ và động từ để tăng điểm Trôi chảy.".to_string());
        } else {
            tips.push(match school_level {
                "cap1" => "Con nói câu rất rõ ràng và dễ thương! Tiếp tục phát huy nhé! 🌟".to_string(),
                "cap2" => "Câu diễn đạt tự nhiên và đúng ngữ pháp! Bạn có thể thêm từ nối như 'also' hoặc 'because'.".to_string(),
                _ => "Cấu trúc mạch lạc! Hãy thử dùng thêm từ vựng học thuật hoặc ví dụ cụ thể ở lượt tiếp theo.".to_string(),
            });
        }
    }

    (corrected, native_upgrade, tips.join(" "))
}

/// Evaluates which conversation goals (indices 0..goals.len()) have been addressed across history + current utterance.
pub fn detect_completed_goals(
    goals: &[String],
    already_completed: &[usize],
    user_message: &str,
    turn_index: usize,
) -> Vec<usize> {
    let lower = user_message.to_lowercase();
    let mut newly = Vec::new();

    for (idx, goal) in goals.iter().enumerate() {
        if already_completed.contains(&idx) {
            continue;
        }
        let g = goal.to_lowercase();
        let matched = if idx == 0 {
            // Goal 1: usually greeting, introducing, or answering the opening prompt
            lower.contains("hello")
                || lower.contains("hi")
                || lower.contains("good ")
                || lower.contains("name")
                || lower.contains("want")
                || lower.contains("like")
                || lower.contains("think")
                || lower.contains("believe")
                || lower.contains("would")
                || lower.contains("excuse")
                || lower.split_whitespace().count() >= 3
        } else if g.contains("cảm ơn")
            || g.contains("tạm biệt")
            || g.contains("thank")
            || g.contains("bye")
            || g.contains("kết thúc")
        {
            lower.contains("thank") || lower.contains("bye") || lower.contains("see you") || turn_index >= 4
        } else if g.contains("giá") || g.contains("bao nhiêu") || g.contains("cost") || g.contains("price") || g.contains("vé") {
            lower.contains("how much") || lower.contains("price") || lower.contains("cost") || lower.contains("ticket") || lower.contains("pay") || turn_index >= 2
        } else if g.contains("lý do") || g.contains("ví dụ") || g.contains("why") || g.contains("example") || g.contains("giải thích") {
            lower.contains("because") || lower.contains("for example") || lower.contains("since") || lower.split_whitespace().count() >= 7
        } else {
            // General mid/late goal completion based on meaningful turn progress
            (idx == 1 && turn_index >= 1 && lower.split_whitespace().count() >= 4)
                || (idx >= 2 && turn_index >= 2 && lower.split_whitespace().count() >= 4)
        };

        if matched {
            newly.push(idx);
        }
    }

    newly
}

/// Multi-turn scenario-aware offline roleplay engine with stateful turn progression.
pub fn generate_offline_roleplay_turn(
    input: &RoleplayTurnInput,
    history: &[ChatMessageRecord],
    error_note: Option<String>,
) -> RoleplayTurnResponse {
    let user_turns = history.iter().filter(|m| m.role == "user").count();
    let lower = input.user_message.to_lowercase();
    let (corrected_en, native_upgrade_en, base_tip) =
        analyze_utterance_coaching(&input.user_message, &input.school_level);

    let goals = input.goals.as_deref().unwrap_or(&[]);
    let already = input.completed_goals.as_deref().unwrap_or(&[]);
    let newly_completed_goals = detect_completed_goals(goals, already, &input.user_message, user_turns);

    let (reply_en, reply_vi, hints) = match input.scenario_id.as_str() {
        "c1-roleplay-1" => match user_turns {
            0 => (
                "Yummy choice! Would you like your ice cream in a crunchy cone or a cute cup?",
                "Lựa chọn ngon quá! Con muốn đựng kem trong ốc quế giòn hay cốc xinh xắn?",
                vec![
                    hint("In a cone, please!", "Đựng trong ốc quế ạ!"),
                    hint("I want a cup, please.", "Cho con một cốc ạ."),
                ],
            ),
            1 => (
                "Here you go! Do you want colorful sprinkles or fresh strawberries on top? It is only 2 dollars!",
                "Của con đây! Con có muốn rắc cốm màu hay dâu tươi lên trên không? Chỉ 2 đô thôi nhé!",
                vec![
                    hint("Yes, strawberries please! How much is it?", "Dạ có dâu tây ạ! Bao nhiêu tiền thế ạ?"),
                    hint("How much does it cost?", "Món này giá bao nhiêu ạ?"),
                ],
            ),
            _ => (
                "It is two dollars, and you are very polite! Enjoy your sweet ice cream and see you again!",
                "Tổng cộng 2 đô nha, con thật là lễ phép! Chúc con ăn kem ngon miệng và hẹn gặp lại!",
                vec![
                    hint("Thank you very much! Goodbye!", "Con cảm ơn rất nhiều! Tạm biệt ạ!"),
                    hint("See you next time!", "Hẹn gặp lại lần sau ạ!"),
                ],
            ),
        },
        "c1-roleplay-2" => match user_turns {
            0 => (
                "Nice to meet you! My name is Tim. What is your favorite subject at school?",
                "Rất vui được gặp bạn! Tên mình là Tim. Môn học yêu thích của bạn ở trường là gì?",
                vec![
                    hint("My favorite subject is English.", "Môn yêu thích của mình là Tiếng Anh."),
                    hint("I like Art and Music!", "Mình thích Mỹ thuật và Âm nhạc!"),
                ],
            ),
            1 => (
                "Cool! I love that too. What do you like doing at break time with your friends?",
                "Tuyệt quá! Mình cũng thích thế. Giờ ra chơi bạn thích làm gì cùng các bạn?",
                vec![
                    hint("I like playing badminton in the yard.", "Mình thích chơi cầu lông ở sân trường."),
                    hint("We read funny books together.", "Bọn mình đọc sách truyện cùng nhau."),
                ],
            ),
            _ => (
                "That sounds super fun! Let's be good friends and study together tomorrow!",
                "Nghe vui thật đấy! Chúng mình làm bạn thân và cùng học vào ngày mai nhé!",
                vec![
                    hint("Yes! See you tomorrow, Tim!", "Đồng ý! Hẹn gặp lại ngày mai nha Tim!"),
                    hint("Thank you! Bye!", "Cảm ơn bạn! Tạm biệt!"),
                ],
            ),
        },
        "c1-roleplay-3" => match user_turns {
            0 => (
                "Oh, let me check your pet gently! What is your pet's name, and what happened today?",
                "Ồ, để bác sĩ khám nhẹ cho bé thú cưng nhé! Bé tên gì và hôm nay bị sao thế?",
                vec![
                    hint("My puppy is Milo. He looks tired.", "Chú cún của con tên Milo. Bạn ấy trông mệt mỏi."),
                    hint("My cat didn't eat breakfast.", "Mèo của con không ăn bữa sáng."),
                ],
            ),
            1 => (
                "Don't worry! It just needs some warm water and rest. Does it like playing outside?",
                "Đừng lo lắng nhé! Bé chỉ cần uống nước ấm và nghỉ ngơi thôi. Bé có thích chơi ngoài sân không?",
                vec![
                    hint("Yes, it loves running in the garden.", "Dạ có, bé thích chạy trong vườn."),
                    hint("No, it likes sleeping on the sofa.", "Không ạ, bé thích ngủ trên ghế sofa."),
                ],
            ),
            _ => (
                "Everything will be fine! Give your pet a gentle hug and bring it back next week. Goodbye!",
                "Mọi chuyện sẽ ổn thôi! Hãy ôm bé thật nhẹ và đưa quay lại vào tuần tới nhé. Tạm biệt!",
                vec![
                    hint("Thank you, Doctor! Goodbye!", "Con cảm ơn bác sĩ ạ! Tạm biệt!"),
                    hint("Thank you for helping Milo!", "Cảm ơn bác sĩ đã giúp Milo!"),
                ],
            ),
        },
        "c1-roleplay-4" => match user_turns {
            0 => (
                "Sure! Today we have rice with fried chicken, vegetable soup, and fresh orange juice. Which meal would you like?",
                "Chắc chắn rồi! Hôm nay có cơm gà chiên, canh rau và nước cam tươi. Con muốn chọn phần nào?",
                vec![
                    hint("I would like rice with chicken, please.", "Cho con phần cơm gà ạ."),
                    hint("Can I have vegetable soup and juice?", "Cho con canh rau và nước cam được không ạ?"),
                ],
            ),
            1 => (
                "Great choice! Would you like an apple or a banana for dessert?",
                "Lựa chọn tuyệt vời! Con muốn tráng miệng bằng táo hay chuối?",
                vec![
                    hint("A sweet red apple, please!", "Cho con một quả táo đỏ ngọt ạ!"),
                    hint("I prefer a yellow banana, thank you.", "Con thích chuối vàng hơn, cảm ơn cô."),
                ],
            ),
            _ => (
                "Here is your healthy lunch tray! Remember to wash your hands before eating. Have a nice lunch!",
                "Khay cơm trưa đầy đủ dinh dưỡng của con đây! Nhớ rửa tay trước khi ăn nhé. Chúc ngon miệng!",
                vec![
                    hint("Thank you! See you tomorrow!", "Con cảm ơn! Hẹn gặp lại ngày mai!"),
                ],
            ),
        },
        "c1-roleplay-5" => match user_turns {
            0 => (
                "What a cheerful choice for Tet! Do you want a small size or a medium size, and what bright color do you like best?",
                "Lựa chọn đón Tết thật rực rỡ! Con thích cỡ nhỏ hay vừa, và con yêu màu sắc tươi sáng nào nhất?",
                vec![
                    hint("I like a small red jacket, please.", "Con thích chiếc áo khoác đỏ cỡ nhỏ ạ."),
                    hint("Yellow looks sunny and lucky for Tet!", "Màu vàng trông tươi tắn và may mắn cho ngày Tết ạ!"),
                ],
            ),
            1 => (
                "It fits you nicely! That Tet outfit costs ten shiny coins. Would you like a gift bag too?",
                "Vừa vặn với con quá! Bộ đồ Tết đó giá mười đồng xu lấp lánh. Con có muốn lấy thêm túi quà không?",
                vec![
                    hint("Yes, please! How much is it again?", "Dạ có ạ! Giá bao nhiêu nữa ạ?"),
                    hint("Yes, thank you! Happy New Year!", "Vâng ạ, cảm ơn bạn Gấu! Chúc mừng năm mới!"),
                ],
            ),
            _ => (
                "Here is your Tet gift bag! Wishing you and your family health, joy, and good luck!",
                "Túi quà Tết của con đây! Chúc con và gia đình sức khỏe, niềm vui và thật nhiều may mắn nhé!",
                vec![
                    hint("Thank you so much! Happy Tet Holiday!", "Cảm ơn bạn rất nhiều! Chúc mừng Tết vui vẻ!"),
                ],
            ),
        },
        "c1-roleplay-6" => match user_turns {
            0 => (
                "Thank you for sharing your name and letting me sit here! My favorite subject is English and Art. What game do we play at break time?",
                "Cảm ơn bạn đã giới thiệu tên và cho mình ngồi cùng nhé! Môn mình thích nhất là Tiếng Anh và Mỹ thuật. Giờ ra chơi lớp mình hay chơi trò gì thế?",
                vec![
                    hint("We play jump rope and badminton in the yard!", "Chúng mình chơi nhảy dây và cầu lông ngoài sân đấy!"),
                    hint("Let's walk to the playground together at break time.", "Giờ ra chơi cùng mình ra sân chơi nhé."),
                ],
            ),
            1 => (
                "That sounds super fun! Now I feel much happier and braver about my new class!",
                "Nghe vui quá! Giờ mình thấy vui vẻ và dạn dĩ hơn hẳn với lớp học mới rồi!",
                vec![
                    hint("You are welcome! We will be great friends!", "Không có gì đâu! Chúng ta sẽ là những người bạn tuyệt vời!"),
                ],
            ),
            _ => (
                "Yay! Let's eat lunch and play games together after class, my new friend!",
                "Hoan hô! Tan học chúng mình cùng ăn trưa và chơi trò chơi nhé, bạn mới ơi!",
                vec![
                    hint("See you at break time, Tom!", "Hẹn gặp bạn giờ ra chơi nhé, Tom!"),
                ],
            ),
        },
        "c1-roleplay-7" => match user_turns {
            0 => (
                "Sure, here is the shiny race car! Be gentle with its red wheels. Do you also have a favorite toy or book to share?",
                "Chắc chắn rồi, chiếc xe đua lấp lánh của bạn đây! Nhớ chơi nhẹ tay với bánh xe đỏ nhé. Bạn cũng có món đồ chơi hay sách truyện nào muốn chia sẻ không?",
                vec![
                    hint("Yes! You can play with my wooden robot.", "Có chứ! Bạn chơi chú rô-bốt gỗ của mình nhé."),
                    hint("Look at my colorful comic book—we can read it together!", "Xem quyển truyện tranh sặc sỡ của mình nè—tụi mình đọc cùng nhau!"),
                ],
            ),
            1 => (
                "Whoa, your toy is awesome! Sharing makes playtime twice as fun, doesn't it?",
                "Chà, đồ chơi của bạn xịn quá! Chia sẻ làm giờ chơi vui gấp đôi luôn nhỉ?",
                vec![
                    hint("Yes, sharing is fun! Thank you for the race car.", "Đúng rồi, chia sẻ thật vui! Cảm ơn bạn cho mượn xe đua nhé."),
                ],
            ),
            _ => (
                "Thank you for playing so kindly today! Let's trade toys again tomorrow after school!",
                "Cảm ơn bạn hôm nay chơi thật ngoan nhé! Ngày mai tan học tụi mình đổi đồ chơi tiếp nha!",
                vec![
                    hint("Thank you, Lily! See you tomorrow!", "Cảm ơn Lily! Hẹn gặp lại ngày mai!"),
                ],
            ),
        },
        "c1-roleplay-8" => match user_turns {
            0 => (
                "Great choice, Space Explorer! Look closely through the shiny telescope. What color or shape do you see—and do you want to ask anything about astronauts?",
                "Lựa chọn tuyệt vời, Nhà thám hiểm Vũ trụ! Nhìn qua kính thiên văn lấp lánh kìa. Con thấy màu sắc hay hình dáng gì — và con có câu hỏi nào về phi hành gia không?",
                vec![
                    hint("I see bright red Mars! Can astronauts float inside their rocket?", "Con thấy Sao Hỏa đỏ rực! Phi hành gia có bay lơ lửng trong tên lửa được không ạ?"),
                    hint("Look at our blue Earth! Why do astronauts wear white space suits?", "Nhìn Trái Đất xanh của tụi mình kìa! Sao phi hành gia mặc đồ trắng vậy ạ?"),
                ],
            ),
            1 => (
                "Yes! In space there is almost no gravity, so astronauts float around and wear special white suits to stay warm and safe. Would you like a glowing rocket sticker before leaving?",
                "Đúng rồi! Ngoài vũ trụ gần như không có trọng lực nên các chú bay lơ lửng và mặc bộ đồ trắng đặc biệt để giữ ấm an toàn. Con có muốn nhận một sticker tên lửa phát sáng trước khi về không?",
                vec![
                    hint("Yes, please! Thank you so much, Captain Star!", "Dạ có ạ! Con cảm ơn Thuyền trưởng Sao nhiều ạ!"),
                ],
            ),
            _ => (
                "Here is your Junior Astronaut badge! Keep dreaming big and practicing English every day!",
                "Huy hiệu Phi hành gia nhí của con đây! Hãy tiếp tục ước mơ lớn và luyện tiếng Anh mỗi ngày nhé!",
                vec![
                    hint("Thank you, Captain Star! Goodbye!", "Con cảm ơn Thuyền trưởng Sao! Tạm biệt ạ!"),
                ],
            ),
        },
        "c1-roleplay-9" => match user_turns {
            0 => (
                "Thank you for sharing your feelings honestly! Remember, even small steps count—would you like to practice one cheerful sentence together before class?",
                "Cảm ơn bạn đã chia sẻ cảm xúc thật lòng! Nhớ nhé, từng bước nhỏ đều quý giá — mình cùng tập đọc trước một câu vui vẻ trước giờ học nha?",
                vec![
                    hint("Yes, please! Let's read one sentence slowly together.", "Có chứ! Mình cùng đọc chậm một câu nha."),
                    hint("I feel calmer now—what makes you smile at school, Ben?", "Giờ mình thấy bình tĩnh hơn rồi — ở trường điều gì làm Ben vui vậy?"),
                ],
            ),
            1 => (
                "Reading stories together with friends always makes me smile! Look—you already spoke English clearly twice in a row. Ready to high-five?",
                "Đọc truyện cùng bạn bè luôn làm mình mỉm cười! Kìa — bạn vừa nói tiếng Anh rõ ràng hai lần liên tiếp rồi đấy. Đập tay nào!",
                vec![
                    hint("High-five, Ben! Let's go play outside at break time!", "Đập tay nào Ben! Giờ ra chơi tụi mình ra sân chơi nhé!"),
                ],
            ),
            _ => (
                "Awesome teamwork! Whenever you feel shy or nervous, just take a deep breath and remember Bibo and your friends are cheering for you!",
                "Tinh thần đồng đội tuyệt vời! Bất cứ khi nào thấy ngại hay hồi hộp, cứ hít sâu và nhớ rằng Bibo cùng bạn bè luôn cổ vũ cho bạn nhé!",
                vec![
                    hint("Thank you for being a kind friend, Ben!", "Cảm ơn Ben đã là người bạn thật tốt!"),
                ],
            ),
        },
        "c2-roleplay-1" => match user_turns {
            0 => {
                if lower.contains("solar") {
                    (
                        "A solar oven is awesome! What materials should we bring to build it cleanly and safely?",
                        "Bếp năng lượng mặt trời tuyệt đấy! Nhóm mình nên mang những vật liệu nào để làm cho gọn và an toàn?",
                        vec![
                            hint("We need a cardboard box, foil, and black paper.", "Chúng ta cần hộp bìa, giấy bạc và giấy đen."),
                            hint("Let's use recycled boxes to save money.", "Hãy dùng hộp tái chế để tiết kiệm chi phí."),
                        ],
                    )
                } else {
                    (
                        "Water filters are super practical! How should we divide the tasks between us before Friday?",
                        "Bộ lọc nước rất thiết thực đấy! Chúng mình nên chia công việc thế nào trước thứ Sáu?",
                        vec![
                            hint("I can bring sand and charcoal, and you prepare the slides.", "Mình mang cát và than hoạt tính, bạn làm slide nhé."),
                            hint("Let's test the filter together after school.", "Sau giờ học mình cùng thử nghiệm bộ lọc nhé."),
                        ],
                    )
                }
            }
            1 => (
                "That plan makes total sense! Who should present the introduction part in front of the class?",
                "Kế hoạch đó rất hợp lý! Ai sẽ thuyết trình phần mở đầu trước lớp nhỉ?",
                vec![
                    hint("I can introduce the problem if you explain the results.", "Mình giới thiệu vấn đề còn bạn giải thích kết quả nhé."),
                    hint("Let's practice our presentation twice tomorrow.", "Ngày mai chúng mình tập thuyết trình hai lần nhé."),
                ],
            ),
            _ => (
                "Deal! Thanks for cooperating so well—our science project is going to rock!",
                "Chốt nhé! Cảm ơn bạn đã hợp tác rất ăn ý—dự án khoa học của tụi mình chắc chắn sẽ rất đỉnh!",
                vec![
                    hint("Thank you! See you at the library tomorrow.", "Cảm ơn bạn! Hẹn gặp ở thư viện ngày mai."),
                ],
            ),
        },
        "c2-roleplay-2" => match user_turns {
            0 => (
                "Walk straight for two blocks, then turn left at the central post office. Do you need a student ticket or an adult ticket?",
                "Bạn đi thẳng hai khu nhà, rồi rẽ trái ở bưu điện trung tâm. Bạn cần vé học sinh hay vé người lớn?",
                vec![
                    hint("One student ticket, please. How much is it?", "Cho mình một vé học sinh. Giá bao nhiêu vậy?"),
                    hint("Two student tickets, please!", "Cho mình hai vé học sinh nhé!"),
                ],
            ),
            1 => (
                "Student tickets are 30,000 VND each, and the museum closes at 5 PM. Would you like a free map of the exhibition halls?",
                "Vé học sinh giá 30.000đ mỗi vé và bảo tàng đóng cửa lúc 5 giờ chiều. Bạn có muốn lấy bản đồ khu trưng bày miễn phí không?",
                vec![
                    hint("Yes, please! Which hall is the most interesting?", "Có ạ! Phòng trưng bày nào thú vị nhất vậy?"),
                    hint("Thank you! Where is the dinosaur gallery?", "Cảm ơn bạn! Khu khủng long ở đâu ạ?"),
                ],
            ),
            _ => (
                "The second floor gallery is amazing! Enjoy your museum visit and have a wonderful afternoon!",
                "Phòng trưng bày tầng 2 rất tuyệt đấy! Chúc bạn tham quan bảo tàng vui vẻ!",
                vec![
                    hint("Thank you so much for your help!", "Cảm ơn bạn rất nhiều vì đã giúp đỡ!"),
                ],
            ),
        },
        "c2-roleplay-3" => match user_turns {
            0 => (
                "Certainly! We have a quiet window table ready for four people. Would you like to order drinks first?",
                "Chắc chắn rồi! Nhà hàng có bàn cạnh cửa sổ yên tĩnh cho 4 người. Bạn muốn gọi đồ uống trước không?",
                vec![
                    hint("Yes, four glasses of fresh orange juice, please.", "Dạ có, cho 4 ly nước cam tươi ạ."),
                    hint("Could we see the menu for main dishes?", "Cho chúng tôi xem thực đơn món chính được không?"),
                ],
            ),
            1 => (
                "Today's special is grilled salmon with roasted vegetables and pho noodles. Does anyone in your family have food allergies?",
                "Món đặc biệt hôm nay là cá hồi nướng rau củ và phở bò. Nhà mình có ai bị dị ứng thực phẩm nào không ạ?",
                vec![
                    hint("No allergies. We will take two grilled salmon dishes.", "Không ai dị ứng ạ. Cho 2 phần cá hồi nướng."),
                    hint("My sister doesn't eat spicy food.", "Em gái mình không ăn đồ cay."),
                ],
            ),
            _ => (
                "Noted! Your dishes will arrive in ten minutes. Thank you for dining with us tonight!",
                "Đã ghi nhận ạ! Món ăn sẽ lên sau 10 phút nữa. Cảm ơn gia đình đã dùng bữa tại nhà hàng!",
                vec![
                    hint("Thank you! Everything looks delicious.", "Cảm ơn bạn! Mọi thứ trông thật ngon."),
                ],
            ),
        },
        "c2-roleplay-4" => match user_turns {
            0 => (
                "That is awesome to hear about Vietnam! What traditional festival or food from your hometown would you recommend to international friends?",
                "Nghe về Việt Nam thật tuyệt! Bạn sẽ giới thiệu lễ hội truyền thống hay món ăn quê hương nào cho bạn bè quốc tế?",
                vec![
                    hint("I would recommend Tet Holiday and delicious Pho.", "Mình sẽ giới thiệu Tết Nguyên Đán và món Phở ngon tuyệt."),
                    hint("You should try Banh Mi because it is crispy.", "Bạn nên thử Bánh Mì vì vỏ rất giòn."),
                ],
            ),
            1 => (
                "I'd love to try that! What hobby helps you practice English with friends online?",
                "Mình rất muốn thử! Sở thích nào giúp bạn luyện tiếng Anh với bạn bè trên mạng?",
                vec![
                    hint("I enjoy watching science videos and playing quiz games.", "Mình thích xem video khoa học và chơi đố vui."),
                    hint("Reading comics and chatting in English clubs help me a lot.", "Đọc truyện và trò chuyện ở CLB tiếng Anh giúp mình rất nhiều."),
                ],
            ),
            _ => (
                "Let's stay in touch after camp! Thank you for sharing your culture so warmly today.",
                "Hãy giữ liên lạc sau trại hè nhé! Cảm ơn bạn hôm nay đã chia sẻ văn hóa quê hương thật ấm áp.",
                vec![
                    hint("Thank you! Hope to visit your country someday!", "Cảm ơn bạn! Hy vọng một ngày nào đó mình sẽ thăm đất nước bạn!"),
                ],
            ),
        },
        "c2-roleplay-5" => match user_turns {
            0 => (
                "That sounds like a fantastic cultural booth! How will your team decorate the space and divide the preparation tasks?",
                "Nghe thật tuyệt vời cho một gian hàng văn hóa! Nhóm em định trang trí không gian và phân công chuẩn bị thế nào?",
                vec![
                    hint("We can hang Hoi An silk lanterns and prepare eco-friendly paper plates.", "Chúng em có thể treo đèn lồng lụa Hội An và chuẩn bị đĩa giấy thân thiện môi trường."),
                    hint("I will bring posters while my friend explains Vietnamese traditions in English.", "Em sẽ mang áp phích còn bạn em thuyết trình truyền thống Việt Nam bằng tiếng Anh."),
                ],
            ),
            1 => (
                "Great teamwork! Let's also set up two sorting bins behind the booth so our festival stays clean and green.",
                "Phối hợp nhóm rất tốt! Nhớ đặt thêm hai thùng phân loại rác phía sau gian hàng để ngày hội xanh – sạch nhé.",
                vec![
                    hint("Definitely! We will encourage visitors to recycle paper cups too.", "Chắc chắn ạ! Tụi em sẽ nhắc khách tái chế cốc giấy nữa ạ."),
                    hint("Thank you for guiding our group, Ms. Mai!", "Em cảm ơn cô Mai đã hướng dẫn nhóm ạ!"),
                ],
            ),
            _ => (
                "Everything is well planned! Wishing your team a vibrant and unforgettable Culture Day!",
                "Mọi thứ đã sẵn sàng rồi! Chúc nhóm em có một Ngày hội Văn hóa thật rực rỡ và đáng nhớ!",
                vec![
                    hint("Thank you, Ms. Mai! See you on Saturday!", "Em cảm ơn cô Mai! Hẹn gặp cô thứ Bảy ạ!"),
                ],
            ),
        },
        "c2-roleplay-6" => match user_turns {
            0 => (
                "Nice! Strong curiosity and clear writing fit our Press Club well. What school topic or student story would you pitch for your first issue?",
                "Tuyệt! Sự ham tìm tòi và viết mạch lạc rất hợp với CLB Báo chí. Bạn muốn đề xuất chủ đề học đường hay câu chuyện học sinh nào cho số báo đầu tiên?",
                vec![
                    hint("I'd love to spotlight how students keep our campus green and plastic-free.", "Mình muốn viết bài tôn vinh cách các bạn giữ trường xanh và không rác nhựa."),
                    hint("Let's interview classmates on balancing exam prep and healthy sleep.", "Mình sẽ phỏng vấn bạn bè cách cân bằng ôn thi và giấc ngủ lành mạnh."),
                ],
            ),
            1 => (
                "Compelling pitch! Can you commit to turning in drafts every Thursday afternoon before layout?",
                "Đề tài rất hấp dẫn! Bạn có cam kết nộp bản thảo đúng hạn vào chiều thứ Năm hằng tuần trước khi dàn trang không?",
                vec![
                    hint("Yes, I manage my time carefully and will always meet Thursday deadlines!", "Chắc chắn ạ, mình quản lý thời gian tốt và sẽ luôn nộp đúng hạn thứ Năm!"),
                ],
            ),
            _ => (
                "Welcome aboard our Press Club, young reporter! Check our notice board on Monday for your first press pass.",
                "Chào mừng phóng viên trẻ gia nhập CLB Báo chí! Thứ Hai hãy xem bảng tin để nhận thẻ phóng viên đầu tiên nhé.",
                vec![
                    hint("Thank you so much, Minh Anh! I'm excited to start!", "Cảm ơn Minh Anh nhiều! Mình rất háo hức bắt đầu!"),
                ],
            ),
        },
        "c2-roleplay-7" => match user_turns {
            0 => (
                "Thanks for telling me! How many hours do you sleep each night, and how much water do you drink during school breaks?",
                "Cảm ơn em đã chia sẻ! Mỗi tối em ngủ mấy tiếng và giờ ra chơi em có uống đủ nước không?",
                vec![
                    hint("I usually sleep around 7 hours and drink two small bottles of water.", "Em thường ngủ khoảng 7 tiếng và uống 2 chai nước nhỏ ạ."),
                    hint("Sometimes I stay up late using my phone after finishing homework.", "Đôi khi làm xong bài em thức muộn xem điện thoại ạ."),
                ],
            ),
            1 => (
                "Got it! Try resting your eyes every 20 minutes of screen use and muting notifications 45 minutes before bed. Does that sound doable?",
                "Cô hiểu rồi! Em hãy cho mắt nghỉ sau mỗi 20 phút nhìn màn hình và tắt thông báo 45 phút trước khi ngủ nhé. Em thấy thực hiện được không?",
                vec![
                    hint("Yes, I will rest my eyes and sleep earlier tonight. Thank you!", "Vâng ạ, tối nay em sẽ cho mắt nghỉ và ngủ sớm hơn. Em cảm ơn cô!"),
                ],
            ),
            _ => (
                "Wonderful! Drink water regularly, keep cycling gently, and come back next week if you still feel tired. Take care!",
                "Tuyệt lắm! Nhớ uống nước đều, đạp xe nhẹ nhàng và quay lại phòng y tế tuần sau nếu còn mỏi nhé. Giữ gìn sức khỏe!",
                vec![
                    hint("Thank you for your helpful advice!", "Em cảm ơn lời khuyên hữu ích của cô ạ!"),
                ],
            ),
        },
        "c2-roleplay-8" => match user_turns {
            0 => (
                "Ooh, crispy bread and aromatic herbs sound mouthwatering! Are there spicy chili peppers inside, or can we ask for a mild version?",
                "Ồ, bánh mì giòn và rau thơm nghe hấp dẫn quá! Bên trong có ớt cay không hay mình có thể xin làm loại không cay?",
                vec![
                    hint("No worries, we can ask the friendly vendor for no chili at all! Would you like sugarcane juice too?", "Đừng lo, mình có thể dặn cô bán hàng không cho ớt đâu! Bạn có muốn uống thêm nước mía không?"),
                    hint("You can try a mild portion first—it tastes sweet, savory, and crunchy.", "Bạn cứ thử phần không cay trước nhé — vị ngọt thanh, mặn mà và giòn rụm."),
                ],
            ),
            1 => (
                "Mild and crunchy with fresh sugarcane juice sounds perfect! How much does a local street meal like that usually cost?",
                "Loại không cay giòn rụm kèm nước mía tươi nghe chuẩn quá! Một phần ăn vỉa hè như vậy thường giá khoảng bao nhiêu?",
                vec![
                    hint("Usually only around 30,000 VND—very affordable for students!", "Thường chỉ khoảng 30.000đ thôi — rất hợp túi tiền học sinh tụi mình!"),
                ],
            ),
            _ => (
                "Awesome! Let's walk to that food stall together right now—I'm excited to practice ordering in Vietnamese too!",
                "Tuyệt vời! Mình cùng đi bộ sang quán đó ngay thôi — mình cũng háo hức tập gọi món bằng tiếng Việt nữa!",
                vec![
                    hint("Sure, let's go! Follow me!", "Chắc chắn rồi, đi thôi! Theo mình nhé!"),
                ],
            ),
        },
        "c2-roleplay-9" => match user_turns {
            0 => (
                "A solar-powered rainwater filter sounds really practical! How did your team test whether the filtered water became noticeably clearer?",
                "Bộ lọc nước mưa năng lượng mặt trời nghe thiết thực đấy! Nhóm em kiểm tra độ trong của nước sau khi lọc bằng cách nào?",
                vec![
                    hint("We measured water turbidity across three trials and saw turbidity drop by eighty percent after two layers.", "Nhóm em đo độ đục qua ba lần thử nghiệm và thấy độ đục giảm 80% sau hai lớp lọc ạ."),
                    hint("We compared the filtered sample with tap water under natural light.", "Tụi em đối chiếu mẫu nước sau lọc với nước máy dưới ánh sáng tự nhiên ạ."),
                ],
            ),
            1 => (
                "Impressive testing! If your team had one more month to upgrade this prototype for school gardens, what feature would you add next?",
                "Thử nghiệm ấn tượng đấy! Nếu có thêm một tháng nâng cấp mô hình này cho vườn trường, em muốn thêm tính năng gì nữa?",
                vec![
                    hint("We would add a simple moisture sensor to water school plants automatically only when the soil is dry.", "Tụi em sẽ gắn thêm cảm biến độ ẩm để chỉ tự động tưới khi đất khô thôi ạ."),
                ],
            ),
            _ => (
                "Thoughtful engineering mindset and confident presentation! Best of luck in the Science Fair finals!",
                "Tư duy kỹ thuật sâu sắc và phần thuyết trình rất tự tin! Chúc nhóm em đạt giải cao vòng chung kết Hội chợ Khoa học nhé!",
                vec![
                    hint("Thank you so much for your encouraging feedback, Ms. Thu!", "Em cảm ơn cô Thu rất nhiều vì những góp ý khích lệ ạ!"),
                ],
            ),
        },
        "c3-roleplay-1" => match user_turns {
            0 => (
                "I appreciate how you handled that challenge! Why did you choose this university major, and how does it align with your long-term goals?",
                "Tôi đánh giá cao cách bạn vượt qua thử thách đó! Tại sao bạn lại chọn ngành học này và nó gắn kết với mục tiêu dài hạn của bạn thế nào?",
                vec![
                    hint("I chose computer science because I want to build accessible educational tools.", "Em chọn khoa học máy tính vì muốn tạo công cụ giáo dục dễ tiếp cận."),
                    hint("This major bridges analytical thinking with real-world community impact.", "Ngành này kết nối tư duy phân tích với tác động cộng đồng thực tế."),
                ],
            ),
            1 => (
                "Compelling vision! If you receive this scholarship, what student initiative would you launch on campus during your first year?",
                "Tầm nhìn rất thuyết phục! Nếu nhận được học bổng này, bạn sẽ khởi xướng hoạt động sinh viên nào trong năm đầu tiên?",
                vec![
                    hint("I would organize peer-mentoring workshops for freshmen from rural areas.", "Em sẽ tổ chức workshop cố vấn đồng đẳng cho tân sinh viên vùng xa."),
                    hint("I hope to co-found a sustainability innovation club.", "Em mong muốn đồng sáng lập câu lạc bộ đổi mới bền vững."),
                ],
            ),
            _ => (
                "Thank you for an insightful interview! Your leadership mindset stands out. Do you have any final question for the committee?",
                "Cảm ơn bạn vì buổi phỏng vấn sâu sắc! Tư duy lãnh đạo của bạn rất nổi bật. Bạn có câu hỏi cuối nào cho hội đồng không?",
                vec![
                    hint("Thank you! How can scholars collaborate with faculty research labs?", "Em cảm ơn ạ! Sinh viên học bổng có thể hợp tác với phòng lab nghiên cứu thế nào ạ?"),
                ],
            ),
        },
        "c3-roleplay-2" => match user_turns {
            0 => (
                "Interesting stance! However, critics argue that over-reliance on AI could weaken students' independent writing and critical reasoning. How would you respond?",
                "Lập trường thú vị đấy! Tuy nhiên, các nhà phê bình lo ngại việc quá phụ thuộc AI sẽ làm yếu kỹ năng viết độc lập và tư duy phản biện. Bạn phản biện ra sao?",
                vec![
                    hint("I agree over-reliance is risky, which is why AI should act as a coach rather than writing answers.", "Tôi đồng ý lạm dụng rất rủi ro, nên AI phải đóng vai trò huấn luyện viên thay vì viết hộ."),
                    hint("When schools require reflection logs, students still think critically.", "Khi nhà trường yêu cầu nhật ký phản tư, học sinh vẫn phải tự tư duy."),
                ],
            ),
            1 => (
                "Well reasoned! Could you suggest one concrete classroom policy that balances innovation with academic integrity?",
                "Lập luận rất chặt chẽ! Bạn có thể đề xuất một quy định cụ thể trong lớp học để cân bằng giữa đổi mới và liêm chính học thuật không?",
                vec![
                    hint("For example, allow AI for brainstorming outlines, but evaluate final drafts in class.", "Ví dụ cho phép dùng AI lên dàn ý nhưng đánh giá bài viết cuối trực tiếp trên lớp."),
                    hint("Teachers can ask students to explain their reasoning orally.", "Giáo viên có thể yêu cầu học sinh giải thích lập luận bằng miệng."),
                ],
            ),
            _ => (
                "Strong closing synthesis! Thank you for a respectful and persuasive academic debate.",
                "Tổng kết rất sắc bén! Cảm ơn bạn đã tham gia cuộc tranh biện học thuật đầy thuyết phục.",
                vec![
                    hint("Thank you for the engaging discussion!", "Cảm ơn bạn vì buổi thảo luận rất thú vị!"),
                ],
            ),
        },
        "c3-roleplay-3" => match user_turns {
            0 => (
                "Your green startup concept sounds promising! Who are your primary target users, and how will you keep the solution affordable for schools?",
                "Ý tưởng khởi nghiệp xanh của bạn rất triển vọng! Người dùng mục tiêu chính là ai và bạn giữ chi phí hợp lý cho trường học bằng cách nào?",
                vec![
                    hint("Our target users are urban high schools, using recycled sensors to cut costs by 40%.", "Khách hàng mục tiêu là các trường THPT đô thị, dùng cảm biến tái chế giảm 40% chi phí."),
                    hint("We offer a freemium dashboard sponsored by local eco-partners.", "Chúng tôi cung cấp gói cơ bản miễn phí nhờ tài trợ của đối tác xanh địa phương."),
                ],
            ),
            1 => (
                "Smart business model! What is the biggest technical or operational risk in your first six months?",
                "Mô hình kinh doanh thông minh! Rủi ro kỹ thuật hoặc vận hành lớn nhất trong 6 tháng đầu là gì?",
                vec![
                    hint("Maintaining user engagement after the first month is our main challenge.", "Duy trì sự gắn kết của người dùng sau tháng đầu là thách thức chính."),
                    hint("Hardware maintenance in humid weather requires durable casing.", "Bảo trì phần cứng trong thời tiết ẩm đòi hỏi vỏ bọc bền bỉ."),
                ],
            ),
            _ => (
                "Great pitch and realistic risk awareness! Our panel will review your prototype soon. Thank you!",
                "Bài thuyết trình rất tốt và nhận thức rủi ro thực tế! Hội đồng sẽ sớm đánh giá bản mẫu của bạn. Cảm ơn nhé!",
                vec![
                    hint("Thank you for your time and valuable feedback!", "Cảm ơn hội đồng đã dành thời gian và góp ý quý báu!"),
                ],
            ),
        },
        "c3-roleplay-4" => match user_turns {
            0 => (
                "I understand how stressful losing luggage can be! Could you describe the color, size, and luggage tag number of your suitcase?",
                "Tôi hiểu việc thất lạc hành lý căng thẳng thế nào! Bạn có thể mô tả màu sắc, kích thước và mã thẻ hành lý của chiếc vali không?",
                vec![
                    hint("It is a medium navy-blue hard-shell suitcase with a yellow ribbon.", "Đó là vali vỏ cứng cỡ trung màu xanh navy có buộc dải ruy-băng vàng."),
                    hint("Here is my baggage claim tag number: VN4082.", "Đây là mã thẻ hành lý của tôi: VN4082."),
                ],
            ),
            1 => (
                "Thank you! Our tracking system shows your suitcase was routed to the next flight arriving at 7 PM. Would you prefer hotel delivery or airport pickup?",
                "Cảm ơn bạn! Hệ thống cho thấy vali đang trên chuyến bay kế tiếp hạ cánh lúc 7 giờ tối. Bạn muốn nhận tại khách sạn hay đến sân bay lấy?",
                vec![
                    hint("Please deliver it to my dormitory address tonight if possible.", "Làm ơn giao tới địa chỉ ký túc xá của tôi tối nay nếu có thể."),
                    hint("Could you email me a confirmation reference number?", "Bạn có thể gửi email mã xác nhận cho tôi không?"),
                ],
            ),
            _ => (
                "Done! Your tracking reference is BP-9921, and our courier will call you tonight. Safe travels!",
                "Xong rồi ạ! Mã theo dõi của bạn là BP-9921 và nhân viên giao nhận sẽ gọi cho bạn tối nay. Chúc chuyến đi bình an!",
                vec![
                    hint("Thank you so much for resolving this quickly!", "Cảm ơn bạn rất nhiều vì đã xử lý nhanh chóng!"),
                ],
            ),
        },
        "c3-roleplay-5" => match user_turns {
            0 => (
                "Interesting initiative! Could you cite a specific Vietnamese intangible heritage tradition and explain how digitization makes it more accessible to youth?",
                "Sáng kiến rất thú vị! Bạn có thể nêu cụ thể một di sản phi vật thể Việt Nam và giải thích số hóa giúp giới trẻ tiếp cận tốt hơn ra sao không?",
                vec![
                    hint("For instance, digitizing Quan Ho folk melodies with bilingual subtitles preserves authentic heritage for global youth.", "Ví dụ, số hóa làn điệu Quan họ kèm phụ đề song ngữ giúp bảo tồn di sản chân thực cho giới trẻ toàn cầu."),
                    hint("Recording master lacquer artisans in 3D allows students worldwide to appreciate craftsmanship safely.", "Ghi hình 3D nghệ nhân sơn mài giúp học sinh khắp nơi chiêm ngưỡng tay nghề tinh xảo."),
                ],
            ),
            1 => (
                "Strong case study! How might international youth delegations collaborate after this forum to turn that vision into a cross-border project?",
                "Ví dụ thực tiễn rất thuyết phục! Các đoàn thanh niên quốc tế có thể hợp tác ra sao sau diễn đàn để biến ý tưởng đó thành dự án xuyên biên giới?",
                vec![
                    hint("We could co-host an annual virtual heritage exchange where students curate local stories.", "Chúng ta có thể đồng tổ chức tuần lễ giao lưu di sản ảo hằng năm nơi học sinh chia sẻ câu chuyện bản địa."),
                    hint("Thank you, Dr. Elena! I welcome partnerships with fellow youth delegates.", "Cảm ơn Tiến sĩ Elena! Em rất hoan nghênh hợp tác cùng các đại biểu trẻ."),
                ],
            ),
            _ => (
                "Thank you for an inspiring contribution to the UNESCO Youth Forum! Your balanced vision of heritage and innovation stands out.",
                "Cảm ơn đóng góp truyền cảm hứng tại Diễn đàn Thanh niên UNESCO! Tầm nhìn cân bằng giữa di sản và đổi mới của bạn rất ấn tượng.",
                vec![
                    hint("Thank you very much for this meaningful dialogue!", "Xin cảm ơn rất nhiều vì cuộc đối thoại ý nghĩa này!"),
                ],
            ),
        },
        "c3-roleplay-6" => match user_turns {
            0 => (
                "That demonstrates strong composure under deadline pressure! What specific skills from our summer internship do you hope to apply—and what questions do you have for our team?",
                "Điều đó cho thấy bản lĩnh xử lý áp lực tiến độ rất tốt! Bạn kỳ vọng ứng dụng kỹ năng gì ở kỳ thực tập hè này—và bạn có câu hỏi nào cho đội ngũ bên anh không?",
                vec![
                    hint("I hope to practice bilingual user documentation and learn agile code reviews. How are interns mentored week to week?", "Em mong được rèn viết tài liệu song ngữ và học review code agile. Thực tập sinh được cố vấn hàng tuần ra sao ạ?"),
                    hint("What defines success for a high school intern in the first four weeks?", "Điều gì đánh giá một thực tập sinh THPT làm tốt trong 4 tuần đầu ạ?"),
                ],
            ),
            1 => (
                "Great question! Every intern pairs with a senior mentor for weekly feedback and contributes to one real user feature by week four. Would you be comfortable presenting in English at our Friday demo?",
                "Câu hỏi rất hay! Mỗi bạn đều có mentor đồng hành góp ý hàng tuần và tham gia tính năng thật vào tuần 4. Bạn có tự tin thuyết trình bằng tiếng Anh ở buổi demo thứ Sáu không?",
                vec![
                    hint("Definitely! Presenting bilingual demos in English is something I truly enjoy.", "Chắc chắn ạ! Thuyết trình demo song ngữ bằng tiếng Anh là điều em rất hứng thú."),
                ],
            ),
            _ => (
                "We appreciate your clarity and enthusiasm! Expect our internship offer update by email early next week. Thank you!",
                "Anh đánh giá cao sự mạch lạc và nhiệt huyết của bạn! Hãy chờ thông báo kết quả thực tập qua email đầu tuần tới nhé. Cảm ơn bạn!",
                vec![
                    hint("Thank you so much for your time, Mr. Kevin!", "Em cảm ơn anh Kevin rất nhiều vì buổi phỏng vấn!"),
                ],
            ),
        },
        "c3-roleplay-7" => match user_turns {
            0 => (
                "That balanced framing actually lowers tension right away! Still, who will handle recording the backup video vs. polishing the slides before Thursday night?",
                "Cách nhìn nhận cân bằng đó thực sự làm dịu căng thẳng ngay! Nhưng ai sẽ phụ trách quay video dự phòng và ai hoàn thiện slide trước tối thứ Năm?",
                vec![
                    hint("Jordan and I can polish the core slides today while Mai records a crisp 90-second demo video as backup.", "Jordan và mình sẽ chỉnh slide chính hôm nay, còn Mai quay video demo 90 giây dự phòng."),
                    hint("Let's run a 10-minute rehearsal tomorrow so everyone feels confident.", "Ngày mai cả nhóm tổng duyệt 10 phút để ai cũng tự tin nhé."),
                ],
            ),
            1 => (
                "Preparing a slide deck plus a recorded backup solves both the reliability worry and shows off our working app! Should we schedule a quick test call tonight?",
                "Làm slide chuẩn kèm video demo dự phòng giải quyết trọn vẹn nỗi lo trục trặc mà vẫn phô diễn được app chạy thật! Tối nay họp kiểm tra nhanh 10 phút nhé?",
                vec![
                    hint("Yes, 8 PM works cleanly for me. Thanks for collaborating constructively, Jordan!", "Nhất trí, 8 giờ tối nhé. Cảm ơn Jordan đã phối hợp xây dựng tích cực!"),
                ],
            ),
            _ => (
                "Our team feels aligned and motivated again! With clear backup planning, Friday's presentation is going to shine.",
                "Cả nhóm lại tìm được tiếng nói chung và đầy động lực rồi! Với phương án dự phòng rõ ràng, bài thuyết trình thứ Sáu chắc chắn sẽ tỏa sáng.",
                vec![
                    hint("Together we've got this! See you at rehearsal!", "Cùng nhau chúng ta sẽ làm tốt! Hẹn gặp ở buổi tổng duyệt!"),
                ],
            ),
        },
        "c3-roleplay-8" => match user_turns {
            0 => (
                "An offline-first design directly addresses rural bandwidth gaps! How would local teachers track student progress without cloud servers?",
                "Thiết kế ưu tiên offline giải quyết trực diện hạn chế đường truyền vùng xa! Vậy giáo viên địa phương theo dõi tiến bộ học sinh bằng cách nào nếu không có server đám mây?",
                vec![
                    hint("Students export compact JSON or printable HTML competency summaries weekly that work cleanly even on shared school tablets.", "Học sinh xuất báo cáo năng lực JSON/HTML gọn nhẹ hàng tuần, hoạt động mượt ngay cả trên máy tính bảng dùng chung ở trường."),
                    hint("Diagnostic analytics compute locally in SQLite so teachers see weak skills right away.", "Hệ thống phân tích chẩn đoán chạy cục bộ trên SQLite để thầy cô thấy ngay kỹ năng cần bù."),
                ],
            ),
            1 => (
                "Smart local diagnostics! Finally, if your pilot receives a youth seed grant, what concrete milestone will you hit in six months?",
                "Phân tích cục bộ rất thông minh! Cuối cùng, nếu dự án thí điểm nhận được tài trợ khởi nghiệp trẻ, bạn sẽ đạt cột mốc cụ thể nào sau 6 tháng?",
                vec![
                    hint("Within six months, we aim to reach 500 rural students and raise average speaking accuracy by twenty percent.", "Trong 6 tháng, tụi em hướng tới tiếp cận 500 học sinh vùng xa và nâng độ chính xác phát âm trung bình thêm 20%."),
                ],
            ),
            _ => (
                "Your presentation balances empathy, technical feasibility, and measurable impact. Thank you for inspiring the Global Youth Forum!",
                "Phần thuyết trình của bạn cân bằng giữa sự thấu cảm, tính khả thi kỹ thuật và tác động đo lường được. Cảm ơn bạn đã truyền cảm hứng cho Diễn đàn!",
                vec![
                    hint("Thank you very much, Dr. Elena!", "Em cảm ơn TS. Elena rất nhiều ạ!"),
                ],
            ),
        },
        "c3-roleplay-9" => match user_turns {
            0 => (
                "A vital critique—study logs alone miss offline reading and family context. If schools do adopt assistive learning analytics, what concrete privacy rule must protect minors?",
                "Một phản biện rất sắc bén — nhật ký trực tuyến bỏ qua việc đọc offline và hoàn cảnh gia đình. Nếu trường học có dùng công cụ phân tích hỗ trợ học tập, quy tắc bảo mật nào phải bảo vệ học sinh?",
                vec![
                    hint("Student logs should stay stored locally or encrypted with parent consent, and never be sold or shared with external advertisers.", "Nhật ký học tập phải lưu cục bộ hoặc mã hóa khi có đồng ý của phụ huynh, tuyệt đối không chia sẻ cho bên quảng cáo."),
                    hint("Transparency dashboards must let students inspect and delete personal history anytime.", "Bảng minh bạch cần cho phép học sinh xem và xóa lịch sử cá nhân bất cứ lúc nào."),
                ],
            ),
            1 => (
                "Well argued! Lastly, how should schools balance AI diagnostic insights with teachers' final pedagogical judgment?",
                "Lập luận rất chặt chẽ! Cuối cùng, nhà trường nên cân bằng giữa gợi ý chẩn đoán của AI và đánh giá sư phạm cuối cùng của giáo viên ra sao?",
                vec![
                    hint("Use AI as a human-in-the-loop assistant that flags weak skills early, while empathetic teachers retain full authority and context.", "Dùng AI như trợ lý có con người giám sát để phát hiện sớm kỹ năng yếu, còn giáo viên giữ toàn quyền quyết định sư phạm."),
                ],
            ),
            _ => (
                "Clear ethical clarity and practical policy balance—thank you for contributing to our Student Tech Ethics Panel!",
                "Quan điểm đạo đức rõ ràng và cân bằng thực tế — cảm ơn bạn đã đóng góp xuất sắc tại Tọa đàm Đạo đức Công nghệ!",
                vec![
                    hint("Thank you, Professor Minh—it was an honor to participate!", "Em cảm ơn Giáo sư Minh — rất vinh dự được tham gia tọa đàm ạ!"),
                ],
            ),
        },
        "gr1-roleplay-int" => match user_turns {
            0 => (
                "Good morning! I am so happy to hear that! What color is your school bag or pencil today?",
                "Chào buổi sáng con! Cô rất vui khi nghe vậy! Hôm nay cặp sách hoặc bút chì của con màu gì thế?",
                vec![
                    hint("My school bag is blue.", "Cặp sách của con màu xanh dương ạ."),
                    hint("I have a red pencil!", "Con có một chiếc bút chì đỏ ạ!"),
                ],
            ),
            1 => (
                "Lovely color! Look at your stickers—do you like apples or bananas for snack time?",
                "Màu đẹp quá! Con nhìn nhãn dán này—giờ ăn nhẹ con thích táo hay chuối nào?",
                vec![
                    hint("I like apples! Thank you, teacher!", "Con thích táo ạ! Con cảm ơn cô!"),
                    hint("Have a nice day, teacher!", "Chúc cô một ngày vui vẻ ạ!"),
                ],
            ),
            _ => (
                "Have a wonderful school day! Walk happily into class!",
                "Chúc con một ngày đi học thật vui! Vào lớp ngoan nhé!",
                vec![hint("Goodbye teacher!", "Tạm biệt cô ạ!")],
            ),
        },
        "gr2-roleplay-int" => match user_turns {
            0 => (
                "Wow, that's cool! Can you also swim or ride a bike in the park? What can't you do yet?",
                "Chà, siêu thế! Cậu có biết bơi hay đạp xe trong công viên không? Còn việc gì cậu chưa biết làm nhỉ?",
                vec![
                    hint("I can ride a bike, but I can't swim yet.", "Tớ biết đi xe đạp, nhưng chưa biết bơi."),
                    hint("Can you sing English songs, Leo?", "Leo có biết hát bài tiếng Anh không?"),
                ],
            ),
            _ => (
                "Yes, I can sing! Let's practice together after school tomorrow—see you!",
                "Tớ hát được đấy! Ngày mai tan học tụi mình cùng tập nhé—hẹn gặp lại!",
                vec![hint("See you tomorrow, Leo!", "Hẹn mai gặp lại nhé Leo!")],
            ),
        },
        "gr3-roleplay-int" => match user_turns {
            0 => (
                "Here you go! Would you like them in blue or yellow? Anything else like a ruler or crayons?",
                "Của con đây! Con thích màu xanh hay màu vàng? Con cần thêm thước kẻ hay sáp màu không?",
                vec![
                    hint("I would like a green ruler, please!", "Con muốn lấy thêm một thước kẻ xanh lá ạ!"),
                    hint("How many crayons are in that box?", "Hộp kia có bao nhiêu cây sáp màu ạ?"),
                ],
            ),
            _ => (
                "There are twelve crayons! Thank you for visiting Happy Stationery, see you soon!",
                "Có mười hai cây sáp màu con nhé! Cảm ơn con đã ghé tiệm sách, hẹn gặp lại!",
                vec![hint("Thank you so much! Goodbye!", "Con cảm ơn cô rất nhiều! Tạm biệt ạ!")],
            ),
        },
        "gr4-roleplay-int" => match user_turns {
            0 => (
                "I'd love to! Board games are super fun because we can laugh together. Would you like some juice first?",
                "Tớ thích lắm! Cờ bàn vui cực kỳ vì tụi mình được cười thỏa thích. Cậu uống chút nước ép trước nhé?",
                vec![
                    hint("Yes, please! What time do you need to go home?", "Dạ có ạ! Mấy giờ cậu phải về nhà thế?"),
                    hint("I like orange juice because it's fresh!", "Tớ thích nước cam vì nó tươi mát!"),
                ],
            ),
            _ => (
                "I go home at five thirty! Let's start our game right now—your turn first!",
                "Năm giờ rưỡi tớ về! Bắt đầu chơi ngay thôi—lượt cậu đi trước đấy!",
                vec![hint("Awesome! Let's roll the dice!", "Tuyệt! Cùng tung xúc xắc nào!")],
            ),
        },
        "gr5-roleplay-int" => match user_turns {
            0 => (
                "That sounds unforgettable! Looking ahead to Grade 6, what habit or subject are you planning to focus on?",
                "Nghe thật khó quên! Hướng tới Lớp 6, em dự định tập trung vào thói quen hay môn học nào?",
                vec![
                    hint("Next year I am going to join the English club and read more books.", "Năm tới em dự định tham gia CLB tiếng Anh và đọc nhiều sách hơn."),
                    hint("Students should sleep early and prepare carefully before Grade 6.", "Học sinh nên ngủ sớm và chuẩn bị kỹ trước khi lên Lớp 6."),
                ],
            ),
            _ => (
                "Wise advice! With that positive mindset, you are going to shine in Grade 6!",
                "Lời khuyên rất chín chắn! Với tinh thần tích cực này, em sẽ tỏa sáng ở Lớp 6!",
                vec![hint("Thank you, Mr. Ryan!", "Em cảm ơn thầy Ryan rất nhiều!")],
            ),
        },
        "gr6-roleplay-int" => match user_turns {
            0 => (
                "Thanks! And what are the rules in the library or science lab—anything we mustn't do?",
                "Cảm ơn bạn! Thế nội quy thư viện hay phòng thí nghiệm có điều gì không được làm không?",
                vec![
                    hint("We mustn't bring food or talk loudly inside the library.", "Chúng ta không được mang đồ ăn hoặc nói to trong thư viện."),
                    hint("If you join the eco club, you will meet helpful seniors!", "Nếu bạn vào CLB Xanh, bạn sẽ gặp các anh chị rất nhiệt tình!"),
                ],
            ),
            _ => (
                "Got it—I'll remember those rules and sign up right away! Thanks for the warm tour!",
                "Mình nhớ rồi—mình sẽ tuân thủ nội quy và đăng ký CLB ngay! Cảm ơn bạn đã dẫn đường nhé!",
                vec![hint("You're welcome! Enjoy your first week!", "Không có gì đâu! Chúc bạn tuần học đầu vui vẻ!")],
            ),
        },
        "gr7-roleplay-int" => match user_turns {
            0 => (
                "Oh, I'd love to see water puppetry! How did villagers perform it in the past compared to today?",
                "Ồ, mình rất muốn xem múa rối nước! Ngày xưa người dân biểu diễn khác với ngày nay thế nào?",
                vec![
                    hint("Villagers used to perform on rice fields, whereas today shows happen in theaters.", "Ngày xưa dân làng từng diễn trên ruộng lúa, còn ngày nay diễn trong nhà hát."),
                    hint("Although instruments look simple, the music sounds amazing, doesn't it?", "Dù nhạc cụ giản dị nhưng âm thanh rất tuyệt, đúng không?"),
                ],
            ),
            _ => (
                "Fascinating! Thank you for being such a great cultural guide today!",
                "Thú vị quá! Cảm ơn bạn hôm nay đã làm hướng dẫn viên văn hóa tuyệt vời!",
                vec![hint("Anytime, Natasha! Enjoy Vietnam!", "Lúc nào cũng sẵn sàng Natasha ơi! Chúc bạn vui ở Việt Nam!")],
            ),
        },
        "gr8-roleplay-int" => match user_turns {
            0 => (
                "Great combination! Since we started yesterday, which part of the checklist have you already finished?",
                "Kết hợp rất hay! Từ hôm qua bắt đầu tới giờ, cậu đã làm xong phần nào của danh sách rồi?",
                vec![
                    hint("I have already drafted five safety tips since last night.", "Từ tối qua mình đã soạn xong năm mẹo an toàn rồi."),
                    hint("Our teacher told us that clear illustrations help younger kids understand faster.", "Cô giáo bảo rằng hình minh họa rõ ràng giúp các em nhỏ hiểu nhanh hơn."),
                ],
            ),
            _ => (
                "Perfect! Let's finalize the layout tonight so we're ready ahead of Friday!",
                "Hoàn hảo! Tối nay tụi mình hoàn thiện bố cục để sẵn sàng trước thứ Sáu nhé!",
                vec![hint("Sounds like a solid plan!", "Kế hoạch quá chuẩn!")],
            ),
        },
        "gr9-roleplay-int" => match user_turns {
            0 => (
                "Wonderful heritage example! If your school launched a Youth Heritage Club next term, how would you deal with busy Grade 9 exam schedules?",
                "Ví dụ di sản rất hay! Nếu kỳ tới trường mở CLB Di sản Trẻ, em sẽ xử lý lịch ôn thi Lớp 9 bận rộn thế nào?",
                vec![
                    hint("If we hosted short weekend workshops, students could look after local heritage without exam burnout.", "Nếu tổ chức hoạt động ngắn cuối tuần, học sinh vừa giữ gìn di sản vừa không bị kiệt sức thi cử."),
                    hint("Practical stories help students look forward to relaxing breaks while revising!", "Những câu chuyện thực tế giúp học sinh hào hứng thư giãn giữa giờ ôn thi!"),
                ],
            ),
            _ => (
                "Thoughtful, balanced, and impressive English fluency! Best wishes for your Grade 10 entrance exam!",
                "Suy nghĩ chín chắn, cân bằng và tiếng Anh rất trôi chảy! Chúc em thi vào Lớp 10 đạt kết quả rực rỡ!",
                vec![hint("Thank you very much, Ms. Libby!", "Em cảm ơn cô Libby rất nhiều ạ!")],
            ),
        },
        _ => match user_turns {
            0 => (
                "Thanks for starting! Could you tell me more details about your main idea or question in this situation?",
                "Cảm ơn bạn đã mở lời! Bạn có thể chia sẻ chi tiết hơn về ý chính hoặc câu hỏi của mình trong tình huống này không?",
                vec![
                    hint("I would like to ask for more information.", "Mình muốn hỏi thêm thông tin."),
                    hint("Let me explain my idea clearly.", "Để mình giải thích rõ ý tưởng của mình."),
                ],
            ),
            1 => (
                "Great point! What is the next step you want to take or discuss together?",
                "Ý hay lắm! Bước tiếp theo bạn muốn thực hiện hoặc thảo luận cùng nhau là gì?",
                vec![
                    hint("Could we agree on a practical plan?", "Chúng ta có thể thống nhất kế hoạch cụ thể không?"),
                    hint("That sounds helpful, thank you!", "Nghe rất hữu ích, cảm ơn bạn!"),
                ],
            ),
            _ => (
                "Wonderful conversation! Thank you for practicing English so confidently today!",
                "Cuộc hội thoại tuyệt vời! Cảm ơn bạn hôm nay đã luyện nói tiếng Anh thật tự tin nhé!",
                vec![hint("Thank you! See you next time!", "Cảm ơn! Hẹn gặp lại lần sau!")],
            ),
        },
    };

    let feedback_vi = match error_note {
        Some(err) => Some(format!("{} (Đang chuyển sang Offline do lỗi: {})", base_tip, err)),
        None => Some(base_tip),
    };

    RoleplayTurnResponse {
        user_transcript: input.user_message.clone(),
        reply_en: reply_en.to_string(),
        reply_vi: reply_vi.to_string(),
        hints,
        feedback_vi,
        corrected_en,
        native_upgrade_en,
        pronunciation_note_vi: None,
        newly_completed_goals,
        safety_flagged: false,
        provider_used: "offline-multiturn".to_string(),
    }
}

/// Deterministic session evaluator when ending a conversation offline or on fallback.
pub fn summarize_session_offline(
    school_level: &str,
    history: &[ChatMessageRecord],
    goals_count: usize,
    completed_goals_count: usize,
) -> RoleplaySessionSummary {
    let user_msgs: Vec<&ChatMessageRecord> =
        history.iter().filter(|m| m.role == "user").collect();
    let turns = user_msgs.len();
    let total_words: usize = user_msgs
        .iter()
        .map(|m| m.content_en.split_whitespace().count())
        .sum();
    let avg_words = if turns > 0 {
        total_words as f64 / turns as f64
    } else {
        0.0
    };

    let target_avg = match school_level {
        "cap1" => 5.0,
        "cap2" => 8.0,
        _ => 12.0,
    };

    let fluency_score = (55.0 + (avg_words / target_avg).min(1.0) * 30.0 + (turns.min(5) as f64) * 3.0)
        .round()
        .clamp(45.0, 98.0) as i32;

    let corrections_count = history
        .iter()
        .filter(|m| m.role == "assistant" && m.corrected_en.is_some())
        .count();
    let grammar_score = (94 - (corrections_count as i32) * 7).clamp(55, 98);

    let goal_pct = if goals_count > 0 {
        ((completed_goals_count as f64 / goals_count as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as i32
    } else {
        100
    };

    let overall_score = ((fluency_score + grammar_score + goal_pct.max(60)) as f64 / 3.0).round() as i32;
    let xp_awarded = (15 + (turns as i32) * 5 + (completed_goals_count as i32) * 10).min(80);

    let mut strengths_vi = vec![format!("Hoàn thành {} lượt trao đổi tiếng Anh liên tục.", turns)];
    if avg_words >= target_avg {
        strengths_vi.push("Độ dài câu trả lời phong phú, đầy đủ ý cho cấp học hiện tại.".to_string());
    }
    if completed_goals_count > 0 {
        strengths_vi.push(format!(
            "Đạt {}/{} mục tiêu giao tiếp của kịch bản.",
            completed_goals_count,
            goals_count.max(1)
        ));
    }

    let next_focus_vi = if corrections_count > 0 {
        "Xem lại các câu gợi ý sửa màu xanh ở trên và lưu các mẫu câu tự nhiên vào Sổ tay SRS.".to_string()
    } else {
        "Thử chuyển sang chế độ Rảnh tay (Hands-free) hoặc tăng tốc độ nghe lên 1.1x để nâng phản xạ!".to_string()
    };

    let useful_phrases = match school_level {
        "cap1" => vec![
            UsefulPhraseItem {
                phrase: "Could I have ..., please?".into(),
                phonetic: "/kʊd aɪ hæv ... pliːz/".into(),
                meaning_vi: "Cho con xin ... với ạ".into(),
                example_en: "Could I have chocolate ice cream, please?".into(),
                example_vi: "Cho con xin một cây kem sô-cô-la ạ?".into(),
            },
            UsefulPhraseItem {
                phrase: "Nice to meet you!".into(),
                phonetic: "/naɪs tuː miːt juː/".into(),
                meaning_vi: "Rất vui được gặp bạn!".into(),
                example_en: "Hello! Nice to meet you at school.".into(),
                example_vi: "Xin chào! Rất vui được gặp bạn ở trường.".into(),
            },
        ],
        "cap2" => vec![
            UsefulPhraseItem {
                phrase: "That makes total sense".into(),
                phonetic: "/ðæt meɪks ˈtoʊtl sens/".into(),
                meaning_vi: "Điều đó hoàn toàn hợp lý".into(),
                example_en: "Your project plan makes total sense!".into(),
                example_vi: "Kế hoạch dự án của bạn hoàn toàn hợp lý!".into(),
            },
            UsefulPhraseItem {
                phrase: "I'd love to...".into(),
                phonetic: "/aɪd lʌv tuː/".into(),
                meaning_vi: "Mình rất thích / rất muốn...".into(),
                example_en: "I'd love to join the science club.".into(),
                example_vi: "Mình rất muốn tham gia câu lạc bộ khoa học.".into(),
            },
        ],
        _ => vec![
            UsefulPhraseItem {
                phrase: "From my perspective".into(),
                phonetic: "/frʌm maɪ pərˈspektɪv/".into(),
                meaning_vi: "Theo góc nhìn của tôi".into(),
                example_en: "From my perspective, AI complements human creativity.".into(),
                example_vi: "Theo góc nhìn của tôi, AI bổ trợ cho sự sáng tạo của con người.".into(),
            },
            UsefulPhraseItem {
                phrase: "Could you clarify...?".into(),
                phonetic: "/kʊd juː ˈklærɪfaɪ/".into(),
                meaning_vi: "Bạn có thể làm rõ ... được không?".into(),
                example_en: "Could you clarify the delivery timeline?".into(),
                example_vi: "Bạn có thể làm rõ thời gian giao nhận được không?".into(),
            },
        ],
    };

    RoleplaySessionSummary {
        overall_score,
        fluency_score,
        grammar_score,
        goal_completion_percent: goal_pct,
        xp_awarded,
        summary_vi: format!(
            "Bạn đã có buổi thực hành giao tiếp dài {} lượt nói (trung bình {:.1} từ/câu). Hãy lưu các cụm từ gợi ý bên dưới vào SRS để dùng tự nhiên hơn!",
            turns, avg_words
        ),
        strengths_vi,
        next_focus_vi,
        useful_phrases,
        provider_used: "offline-coach".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_roleplay_progresses_across_turns() {
        let input0 = RoleplayTurnInput {
            profile_id: "p1".into(),
            scenario_id: "c1-roleplay-1".into(),
            scenario_title: "Buying Ice Cream".into(),
            school_level: "cap1".into(),
            persona: Some("Seller".into()),
            goals: Some(vec![
                "Chào hỏi và chọn vị kem".into(),
                "Hỏi giá tiền".into(),
                "Cảm ơn và tạm biệt".into(),
            ]),
            completed_goals: Some(vec![]),
            user_message: "Hello, I want chocolate ice cream please!".into(),
            audio_base64: None,
        };

        let r0 = generate_offline_roleplay_turn(&input0, &[], None);
        assert!(r0.reply_en.contains("cone") || r0.reply_en.contains("cup"));
        assert!(r0.newly_completed_goals.contains(&0));

        // Simulate turn 1
        let fake_hist = vec![
            ChatMessageRecord {
                id: "1".into(),
                profile_id: "p1".into(),
                scenario_id: "c1-roleplay-1".into(),
                role: "user".into(),
                content_en: "Hello, I want chocolate!".into(),
                content_vi: None,
                hints: vec![],
                feedback_vi: None,
                corrected_en: None,
                native_upgrade_en: None,
                pronunciation_note_vi: None,
                completed_goals: vec![],
                created_at: "".into(),
            },
            ChatMessageRecord {
                id: "2".into(),
                profile_id: "p1".into(),
                scenario_id: "c1-roleplay-1".into(),
                role: "assistant".into(),
                content_en: r0.reply_en.clone(),
                content_vi: None,
                hints: vec![],
                feedback_vi: None,
                corrected_en: None,
                native_upgrade_en: None,
                pronunciation_note_vi: None,
                completed_goals: vec![0],
                created_at: "".into(),
            },
        ];

        let mut input1 = input0.clone();
        input1.user_message = "In a cone, please! How much is it?".into();
        input1.completed_goals = Some(vec![0]);

        let r1 = generate_offline_roleplay_turn(&input1, &fake_hist, None);
        assert_ne!(r1.reply_en, r0.reply_en);
        assert!(r1.newly_completed_goals.contains(&1));
    }

    #[test]
    fn inline_coaching_detects_vietnamese_common_mistakes() {
        let (corr, upgrade, _) = analyze_utterance_coaching("i very like this ice cream", "cap2");
        assert!(corr.is_some());
        assert!(upgrade.is_some());
    }

    #[test]
    fn offline_roleplay_supports_fifth_scenario_each_level() {
        for (sid, lv, msg) in [
            ("c1-roleplay-5", "cap1", "I like a red jacket for Tet!"),
            ("c1-roleplay-6", "cap1", "Yes, please sit here! My name is An."),
            ("c1-roleplay-7", "cap1", "May I play with the race car?"),
            ("c1-roleplay-8", "cap1", "I want to visit red Mars, Captain Star!"),
            ("c1-roleplay-9", "cap1", "I feel a bit nervous about my reading today, Ben."),
            ("c2-roleplay-5", "cap2", "We can showcase Banh Mi and silk lanterns."),
            ("c2-roleplay-6", "cap2", "I enjoy interviewing teachers about clubs."),
            ("c2-roleplay-7", "cap2", "My eyes feel tired after screens."),
            ("c2-roleplay-8", "cap2", "You should try crispy banh mi without chili!"),
            ("c2-roleplay-9", "cap2", "Our solar filter lowers turbidity by eighty percent."),
            ("c3-roleplay-5", "cap3", "Digitizing Quan Ho folk songs with subtitles preserves heritage."),
            ("c3-roleplay-6", "cap3", "I led our school bilingual STEM demo."),
            ("c3-roleplay-7", "cap3", "Let us pair slides with a recorded backup demo."),
            ("c3-roleplay-8", "cap3", "Our offline-first app tracks competency locally."),
            ("c3-roleplay-9", "cap3", "Opaque black-box algorithms risk bias unless humans stay in the loop."),
        ] {
            let resp = generate_offline_roleplay_turn(
                &RoleplayTurnInput {
                    profile_id: "p1".into(),
                    scenario_id: sid.into(),
                    scenario_title: "Scenario 5".into(),
                    school_level: lv.into(),
                    persona: None,
                    goals: Some(vec!["Goal 1".into(), "Goal 2".into(), "Goal 3".into()]),
                    completed_goals: Some(vec![]),
                    user_message: msg.into(),
                    audio_base64: None,
                },
                &[],
                None,
            );
            assert!(!resp.reply_en.is_empty());
            assert!(!resp.reply_vi.is_empty());
            assert!(!resp.hints.is_empty());
        }
    }
}

