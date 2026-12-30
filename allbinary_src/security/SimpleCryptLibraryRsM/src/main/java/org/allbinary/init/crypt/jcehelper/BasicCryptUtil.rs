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
// package org.allbinary.init.crypt.jcehelper
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::io::ByteArrayInputStream::ByteArrayInputStream;
// use crate::java::io::ByteArrayOutputStream::ByteArrayOutputStream;
use crate::java::io::InputStream::InputStream;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::java::lang::Exception::*;
use super::CryptInterface::CryptInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicCryptUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub XML_START: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicCryptUtil
impl crate::java::lang::JavaCycles::JavaTrace for BasicCryptUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
    }
}

pub static BasicCryptUtil_instance: crate::JavaStatic<Option<Rc<RefCell<BasicCryptUtil>>>> = crate::JavaStatic::new(|| BasicCryptUtil::new());

impl BasicCryptUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            tsUtil: None,
            XML_START: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.tsUtil = TsUtil::getInstance();
        this.XML_START = String::from("<?xml");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicCryptUtil>>> {
        return BasicCryptUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getDecryptedInputStream(&mut self, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>, mut cryptInterface: Option<Rc<RefCell<dyn CryptInterface>>>) -> Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> {
        let mut buffer: Option<Rc<RefCell<crate::java::io::OutputStream::OutputStream>>> = crate::java::io::OutputStream::OutputStream::new();
        let mut ch: i32 = 0;
        loop {
            ch = { let java_value = (jcall!(inputStream).as_InputStream_mut().read()).clone(); java_value };
            if ch == -1 {
                break;
            }
            jcall!(buffer).write(ch.clone());
        }
        let mut decrypted: Vec<i8> = jcall!(cryptInterface).decrypt(jcall!(buffer).toByteArray());
        let mut decryptedString: String = String::from_utf8(decrypted.clone().iter().map(|value| *value as u8).collect()).unwrap();
        let mut index: i32 = decryptedString.find(&self.XML_START.clone()).map(|index| index as i32).unwrap_or(-1);
        if index > 0 {
            decryptedString = { let java_value = (decryptedString[(index.clone()) as usize..].to_string()).clone(); java_value };
        }
        return crate::java::io::InputStream::InputStream::new1(jcall!(self.tsUtil).getByteArray(decryptedString.clone())).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
    }
}

