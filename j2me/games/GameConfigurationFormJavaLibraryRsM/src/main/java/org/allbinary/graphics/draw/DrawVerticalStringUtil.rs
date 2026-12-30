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
// package org.allbinary.graphics.draw
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureUtil::OpenGLFeatureUtil;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DrawVerticalStringUtil {
    pub EMPTY_STRING: String,
    pub anchor: i32,
    pub charHeight: i32,
    pub offsetY: i32,
    pub offsetXArray: Vec<i32>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DrawVerticalStringUtil
impl crate::java::lang::JavaCycles::JavaTrace for DrawVerticalStringUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static DrawVerticalStringUtil_instance: crate::JavaStatic<Option<Rc<RefCell<DrawVerticalStringUtil>>>> = crate::JavaStatic::new(|| DrawVerticalStringUtil::new());

impl DrawVerticalStringUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            EMPTY_STRING: String::new(),
            anchor: 0,
            charHeight: 0,
            offsetY: 0,
            offsetXArray: Vec::new(),
        };
        this.EMPTY_STRING = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.anchor = unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }.clone();
        this.offsetXArray = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<DrawVerticalStringUtil>>> {
        return DrawVerticalStringUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String) {
        let mut openGLFeatureUtil: Option<Rc<RefCell<OpenGLFeatureUtil>>> = OpenGLFeatureUtil::getInstance();
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        self.charHeight = { let java_value = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone())).clone(); java_value };
        self.offsetY = 0;
        if J2MEUtil::isHTML() {
            self.charHeight += 1;
        } else if jcall!(openGLFeatureUtil).isAnyThreed() {
            self.charHeight += 2;
            if AndroidUtil::isAndroid() {
            } else {
                self.offsetY = 2 + (self.charHeight * 2 / 3);
            }
        }
        let mut size: i32 = (string.chars().count() as i32);
        let mut aChar: char = '\0';
        let mut offsetXArray: Vec<i32> = vec![0; (size) as usize];
        for index in (0..=size - 1).rev() {
            aChar = { let java_value = (string.chars().nth((index.clone()) as usize).unwrap()).clone(); java_value };
            if jcall!(openGLFeatureUtil).isAnyThreed() {
                offsetXArray[(index) as usize] = crate::javax::microedition::lcdui::Font::Font::charWidthOnReference((font).clone(), aChar.clone()) / 2;
            }
        }
        self.offsetXArray = offsetXArray.clone();
    }
    

    pub fn paintVerticle(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut x: i32, mut y: i32, mut anchor: i32) {
        let mut size: i32 = (string.chars().count() as i32);
        let mut aChar: char = '\0';
        for index in (0..=size - 1).rev() {
            aChar = { let java_value = (string.chars().nth((index.clone()) as usize).unwrap()).clone(); java_value };
            jcall!(graphics).drawChar(aChar.clone(), x + self.offsetXArray[(index) as usize], y + (self.charHeight * index) + self.offsetY, anchor.clone());
        }
    }
    

    pub fn drawCenterString(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut string: String, mut offset: i32, mut length: i32, mut x: i32, mut y: i32) {
        let mut width: i32 = (crate::javax::microedition::lcdui::Font::Font::substringWidthOnReference(({ let receiver = jcall!(graphics).getFont(); receiver }).clone(), string.clone(), offset.clone(), length.clone()) >> 1);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(graphics).drawSubstring(string.clone(), offset.clone(), length.clone(), x - width, y.clone(), self.anchor.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Exception: stringLength: ")).appendint((string.chars().count() as i32)).append(String::from(" offset: ")).appendint(offset.clone()).append(String::from(" currentLength: ")).appendint(length.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("drawCenterString"));
            }
        }
    }
    

    pub fn drawCenterStrings(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut stringArray: Vec<String>, mut maxWidth: i32, mut x: i32, mut y: i32) {
        let mut extraLines: i32 = 0;
        for index in (0..(stringArray.len() as i32)) {
            let mut string: String = stringArray[(index) as usize].clone();
            if string != self.EMPTY_STRING {
                let mut width: i32 = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference(({ let receiver = jcall!(graphics).getFont(); receiver }).clone(), string.clone());
                let mut minTotalLines: i32 = 1;
                if width > maxWidth {
                    minTotalLines = (width / maxWidth) + 1;
                }
                let mut linePortion: i32 = (string.chars().count() as i32) / minTotalLines;
                let mut offset: i32 = 0;
                let mut currentLength: i32 = linePortion.clone();
                let mut size: i32 = (string.chars().count() as i32);
                while offset < size {
                    if offset + currentLength > size {
                        currentLength = size - offset;
                    }
                    if offset + currentLength != size {
                        while currentLength > 0 && stringArray[(index) as usize].chars().nth((offset + currentLength) as usize).unwrap() != ' ' {
                            currentLength -= 1;
                        }
                        if currentLength <= 4 {
                            currentLength = linePortion.clone();
                        }
                    }
                    { let java_arguments = (graphics.clone(), string.clone(), offset.clone(), currentLength.clone(), x.clone(), y + ((index + { let value = extraLines; extraLines += 1; value }) * self.charHeight),); self.drawCenterString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5) };
                    offset = offset + currentLength;
                    currentLength = linePortion.clone();
                }
                extraLines -= 1;
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DrawVerticalStringUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            EMPTY_STRING: String::new(),
            anchor: 0,
            charHeight: 0,
            offsetY: 0,
            offsetXArray: Vec::new(),
        }
    }
}

