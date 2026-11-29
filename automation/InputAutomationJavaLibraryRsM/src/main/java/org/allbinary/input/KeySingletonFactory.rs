//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::awt::event::KeyEvent::KeyEvent;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct KeySingletonFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}

pub static mut KeySingletonFactory_keyStringHashtable: std::cell::LazyCell<Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>> = std::cell::LazyCell::new(|| jcall!(StdUtil::getInstance()).createHashtable());
pub static mut KeySingletonFactory_keyArray: std::cell::LazyCell<Vec<Option<i32>>> = std::cell::LazyCell::new(|| vec![unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_0.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_1.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_2.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_3.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_4.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_5.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_6.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_7.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_8.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_9.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_A.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_B.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_C.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_D.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_E.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_G.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_H.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_I.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_J.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_K.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_L.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_M.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_N.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_O.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_Q.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_R.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_S.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_T.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_U.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_V.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_W.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_X.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_Y.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_Z.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD0.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD1.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD2.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD3.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD4.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD5.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD6.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD7.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD8.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMPAD9.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUM_LOCK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F1.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F2.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F3.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F4.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F5.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F6.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F7.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F8.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F9.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F10.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F11.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F12.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F13.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F14.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F15.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F16.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F17.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F18.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F19.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F20.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F21.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F22.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F23.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_F24.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ACCEPT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ADD.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_AGAIN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ALL_CANDIDATES.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ALPHANUMERIC.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ALT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ALT_GRAPH.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_AMPERSAND.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ASTERISK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_AT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BACK_QUOTE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BACK_SLASH.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BACK_SPACE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BEGIN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BRACELEFT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_BRACERIGHT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CANCEL.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CAPS_LOCK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CIRCUMFLEX.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CLEAR.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CLOSE_BRACKET.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CODE_INPUT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_COLON.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_COMMA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_COMPOSE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CONTEXT_MENU.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CONTROL.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CONVERT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_COPY.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_CUT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_ABOVEDOT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_ABOVERING.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_ACUTE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_BREVE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_CARON.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_CEDILLA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_CIRCUMFLEX.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_DIAERESIS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_DOUBLEACUTE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_GRAVE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_IOTA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_MACRON.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_OGONEK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_SEMIVOICED_SOUND.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_TILDE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DEAD_VOICED_SOUND.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DECIMAL.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DELETE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DIVIDE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DOLLAR.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_DOWN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_END.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ENTER.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_EQUALS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_ESCAPE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_EURO_SIGN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_EXCLAMATION_MARK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_FINAL.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_FIND.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_FULL_WIDTH.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_GREATER.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_HALF_WIDTH.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_HELP.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_HIRAGANA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_HOME.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_INPUT_METHOD_ON_OFF.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_INSERT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_INVERTED_EXCLAMATION_MARK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_JAPANESE_HIRAGANA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_JAPANESE_KATAKANA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_JAPANESE_ROMAN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KANA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KANA_LOCK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KANJI.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KATAKANA.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KP_DOWN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KP_LEFT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KP_RIGHT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_KP_UP.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_LEFT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_LEFT_PARENTHESIS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_LESS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_META.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_MINUS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_MODECHANGE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_MULTIPLY.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NONCONVERT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_NUMBER_SIGN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_OPEN_BRACKET.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PAGE_DOWN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PAGE_UP.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PASTE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PAUSE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PERIOD.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PLUS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PREVIOUS_CANDIDATE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PRINTSCREEN.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_PROPS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_QUOTE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_QUOTEDBL.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_RIGHT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_RIGHT_PARENTHESIS.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SCROLL_LOCK.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SEMICOLON.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SEPARATER.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SEPARATOR.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SHIFT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SLASH.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SPACE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_STOP.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_SUBTRACT.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_TAB.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_UNDEFINED.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_UNDERSCORE.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_UNDO.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_UP.clone() }.clone(), unsafe { crate::java::awt::event::KeyEvent::KeyEvent_VK_WINDOWS.clone() }.clone()]);

impl KeySingletonFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    // Java static initializer: call this once at startup
    pub fn static_init() {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut STATIC_BLOCK: String = String::from("Static Block");
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for index in (0..(unsafe { KeySingletonFactory_keyArray.clone() }.len() as i32)) {
                let mut keyAsString: String = KeyEvent::getKeyText((unsafe { KeySingletonFactory_keyArray.clone() })[(index) as usize].clone());
                jcall!(unsafe { KeySingletonFactory_keyStringHashtable.clone() }).put(crate::java_into_object(keyAsString.clone()), crate::java_into_object((unsafe { KeySingletonFactory_keyArray.clone() })[(index) as usize].clone()));
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from("KeySingleFactory")), STATIC_BLOCK.clone(), crate::java_into_object(e.clone()));
            }
        }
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
    

    pub fn getHashtable() -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return unsafe { KeySingletonFactory_keyStringHashtable.clone() }.clone();
    }
    

    pub fn getInstance(mut index: i32) -> Option<i32> {
        return Some((index.clone()) as i32);
    }
    

    pub fn getArray() -> Vec<Option<i32>> {
        return unsafe { KeySingletonFactory_keyArray.clone() }.clone();
    }

    // Java class initialization: the static initializers, once
    pub fn java_class_init() {
        thread_local! { static JAVA_CLASS_INITIALIZED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
        if JAVA_CLASS_INITIALIZED.with(|initialized| initialized.replace(true)) { return; }
        Self::static_init();
    }
}

