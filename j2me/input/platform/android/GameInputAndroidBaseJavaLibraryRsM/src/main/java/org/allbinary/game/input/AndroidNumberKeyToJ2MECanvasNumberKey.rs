// Generated Code Do Not Modify
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::android::view::KeyEvent::KeyEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AndroidNumberKeyToJ2MECanvasNumberKey {
}

pub static AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap: crate::JavaStatic<Vec<i32>> = crate::JavaStatic::new(|| vec![0; (17) as usize]);

impl AndroidNumberKeyToJ2MECanvasNumberKey {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn init() {
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_0.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM0.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_1.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_2.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM2.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_3.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM3.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_4.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM4.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_5.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM5.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_6.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM6.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_7.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM7.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_8.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM8.with(Clone::clone).clone();
        AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(unsafe { crate::android::view::KeyEvent::KeyEvent_KEYCODE_9.clone() }) as usize] = crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM9.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getKey(mut key: i32) -> i32 {
        if key < (AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone).len() as i32) {
            let mut value: i32 = AndroidNumberKeyToJ2MECanvasNumberKey_androidtoJavaMicroEditionKeyMap.with(Clone::clone)[(key) as usize].clone();
            if value != 0 {
                return value.clone();
            }
        }
        return key.clone();
    }
}

