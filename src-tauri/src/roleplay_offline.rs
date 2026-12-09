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
            ("c2-roleplay-5", "cap2", "We can showcase Banh Mi and silk lanterns."),
            ("c3-roleplay-5", "cap3", "Digitizing Quan Ho folk songs with subtitles preserves heritage."),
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

