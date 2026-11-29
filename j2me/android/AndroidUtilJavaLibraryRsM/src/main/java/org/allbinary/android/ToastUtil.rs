// Generated Code Do Not Modify
// package org.allbinary.android
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::android::content::Context::Context;
use crate::android::view::View::View;
use crate::android::widget::Toast::Toast;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ToastUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}

pub static ToastUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ToastUtil>>>> = crate::JavaStatic::new(|| ToastUtil::new());

impl ToastUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ToastUtil>>> {
        return ToastUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn makeToast(&mut self, mut view: Option<Rc<RefCell<View>>>, mut context: Option<Rc<RefCell<Context>>>, mut message: String, mut time: i32) {
        jcall!(view).post(MakeToast::new(context.clone(), message.clone(), time.clone()));
    }
}

//A member class instead of a local class using the method parameters since most of the converted languages do not have local classes.
pub struct MakeToast {
    pub context: Option<Rc<RefCell<Context>>>,
    pub string: String,
    pub time: i32,
}

impl Runnable for MakeToast {
    fn run(&mut self) { Self::run(self) }
}

impl MakeToast {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
        

        pub fn new_struct(mut context: Option<Rc<RefCell<Context>>>, mut string: String, mut time: i32) -> Self {
            let mut this = Self {
            context: None,
            string: String::new(),
            time: 0,
            };
            this.context = context.clone();
            this.string = string.clone();
            this.time = time.clone();
            this
        }

        pub fn new(mut context: Option<Rc<RefCell<Context>>>, mut string: String, mut time: i32) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(context, string, time))))
        }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                jcall!(Toast::makeText(self.context.clone(), self.string.clone(), self.time.clone())).show();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
                jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}

