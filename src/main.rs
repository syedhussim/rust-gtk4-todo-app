use gtk4::prelude::*;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Button;
use gtk4::Label;
use gtk4::Entry;
use gtk4::TextView;
use gtk4::DropDown;
use gtk4::Calendar;
use gtk4::Box;
use gtk4::Builder;
use gtk4::CssProvider;
use gtk4::gdk;
use std::rc::Rc;
use std::cell::RefCell;
use std::collections::HashMap;
use gtk4::glib::Value;
use gtk4::glib::RustClosure;
use rusqlite::Connection;
use rusqlite::Statement;

fn main() {
    let app = Application::builder()
        .application_id("com.my.app")
        .build();

    app.connect_activate(|app| {

        let provider = CssProvider::new();
        provider.load_from_path("assets/style.css");

        gtk4::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let conn = Connection::open("data.db").unwrap();

        let conn_rc = Rc::new(RefCell::new(conn));

        let sql = "CREATE TABLE IF NOT EXISTS todo (
            id   INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            priority INTEGER,
            due_date TEXT,
            is_completed INTEGER NOT NULL
        );";

        conn_rc.clone()
            .borrow_mut()
            .execute(sql, [])
            .unwrap();

        build_main_window(conn_rc.clone(), app);
    });

    app.run();
}

fn build_main_window(conn_rc : Rc<RefCell<Connection>>, app : &Application) {

    let builder = Builder::from_file("layouts/main_window_layout.xml");

    let main_window : ApplicationWindow = builder.object("main_window").unwrap();

    let item_container : Box = builder.object("item_container").unwrap();
    let open_add_window : Button = builder.object("open_add_window").unwrap();

    let conn_rc_clone = conn_rc.clone();

    let list_items = RustClosure::new_local(move |_: &[Value]| {

        let month_names = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        
        let conn = conn_rc_clone.borrow_mut();
        let mut stm = conn.prepare("SELECT * FROM todo").unwrap();

        let mut rows = stm.query([]).unwrap();

        while let Some(child) = item_container.first_child() {
            item_container.remove(&child);
        }

        let mut items_map : HashMap<String, Vec<(u32, String, String, u8, u8)>> = HashMap::new();

        while let Some(row) = rows.next().unwrap() {

            let id : u32 = row.get(0).unwrap();
            let title : String = row.get(1).unwrap();
            let description : String = row.get(2).unwrap();
            let priority : u8 = row.get(3).unwrap();
            let due_date : String = row.get(4).unwrap();
            let is_completed : u8 = row.get(5).unwrap();
            
            if items_map.contains_key(&due_date){
                items_map.get_mut(&due_date)
                .unwrap()
                .push((id, title, description, priority, is_completed));
            }else{
                items_map.insert(due_date, vec![(id, title, description, priority, is_completed)]);
            }
        }

        for (key, items) in items_map.iter() {

            let due_date_split = key.split("-").collect::<Vec<&str>>();

            let due_date = format!("{} {}", 
                due_date_split[2], 
                month_names[due_date_split[1].parse::<usize>().unwrap() -1]);

            let due_date_label = Label::new(Some(&due_date));
            due_date_label.add_css_class("group-heading");
            due_date_label.set_halign(gtk4::Align::Start);

            let item_group_container = Box::new(gtk4::Orientation::Vertical, 0);
            item_group_container.add_css_class("group_container");
            
            for item in items.iter(){

                let title = item.1.to_owned();
                let description = item.2.to_owned();
                let priority = item.3.to_owned();

                let builder = Builder::from_file("layouts/item_layout.xml");

                let item : Box = builder.object("item").unwrap();

                let title_label : Label = builder.object("title").unwrap();
                title_label.set_label(&title);

                let description_label : Label = builder.object("description").unwrap();
                description_label.set_label(&description);
                description_label.set_wrap(true);
                description_label.set_hexpand(true);

                let priority_label : Label = builder.object("priority").unwrap();
                priority_label.add_css_class(&format!("priority-{}", priority));

                item_group_container.append(&item);
            }

            item_container.append(&due_date_label);
            item_container.append(&item_group_container);
        }
        None
    });

    list_items.invoke::<()>(&[]);

    let conn_rc_clone = conn_rc.clone();

    open_add_window.connect_clicked(move |_| {
        build_add_window(conn_rc_clone.clone(), list_items.clone());
    });

    main_window.set_application(Some(app));
    main_window.show();
}

fn build_add_window(conn_rc : Rc<RefCell<Connection>>, list_items : RustClosure){

    let builder = Builder::from_file("layouts/add_item_window_layout.xml");
    let sub_window : ApplicationWindow = builder.object("sub_window").unwrap();

    let title : Entry = builder.object("title").unwrap();
    let description : TextView = builder.object("description").unwrap();
    let priority : DropDown = builder.object("priority").unwrap();
    let due_date : Calendar = builder.object("due_date").unwrap();
    let save_button : Button = builder.object("save_button").unwrap();

    save_button.connect_clicked(move |_| {

        let title = title.text().to_string();
        let description_buffer = description.buffer();

        let start = description_buffer.start_iter();
        let end = description_buffer.end_iter();

        let description : String = description_buffer.text(&start, &end, false).into();

        let priority = priority.selected();
        let due_date = due_date.date();

        let date_str = format!(
            "{:04}-{:02}-{:02}",
            due_date.year(),
            due_date.month(), 
            due_date.day_of_month()
        );

        {
            let conn = conn_rc.borrow_mut();
            let mut stm: Statement<'_> = conn.prepare("INSERT INTO todo (
                title, description, priority, due_date, is_completed
            ) VALUES (?1, ?2, ?3 , ?4, 0)").unwrap();

            stm.execute((&title,&description, &priority, &date_str)).unwrap();
        }

        list_items.invoke::<()>(&[]);
    });

    sub_window.show();
}

