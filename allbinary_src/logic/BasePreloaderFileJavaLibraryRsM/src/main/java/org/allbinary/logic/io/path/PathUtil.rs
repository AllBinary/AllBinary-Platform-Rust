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
// package org.allbinary.logic.io.path
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::io::file::FilePathData::FilePathData;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::string::StringValidationUtil::StringValidationUtil;
use crate::java::lang::Exception::*;
use super::AbPathData::AbPathData;
use super::AbFilePath::AbFilePath;
use super::AbPath::AbPath;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//Used to correct user input for paths
pub struct PathUtil {
    pub abPathData: Option<Rc<RefCell<AbPathData>>>,
    pub filePathData: Option<Rc<RefCell<FilePathData>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PathUtil
impl crate::java::lang::JavaCycles::JavaTrace for PathUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.abPathData, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.filePathData, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.abPathData);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.filePathData);
    }
}

pub static PathUtil_instance: crate::JavaStatic<Option<Rc<RefCell<PathUtil>>>> = crate::JavaStatic::new(|| PathUtil::new());

impl PathUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<PathUtil>>> {
        return PathUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            abPathData: None,
            filePathData: None,
        };
        this.abPathData = AbPathData::getInstance();
        this.filePathData = FilePathData::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getExtensionWithAbFilePath(&mut self, mut abFilePath: Option<Rc<RefCell<AbFilePath>>>) -> String {
        return { let java_receiver = self.abPathData.clone(); let java_arguments = (jcall!(abFilePath).toString(),); let java_result = jcall!(java_receiver).getExtension(java_arguments.0); java_result };
    }
    

    pub fn getExtensionWithAbPath(&mut self, mut abPath: Option<Rc<RefCell<dyn crate::org::allbinary::logic::io::path::AbPath::AbPathDyn>>>) -> String {
        return { let java_receiver = self.abPathData.clone(); let java_arguments = (jcall!(abPath).toString(),); let java_result = jcall!(java_receiver).getExtension(java_arguments.0); java_result };
    }
    

    // throws Exception
    pub fn getWithoutExtensionWithAbFilePath(&mut self, mut abFilePath: Option<Rc<RefCell<AbFilePath>>>) -> String {
        return { let java_arguments = (jcall!(abFilePath).toString(),); self.getWithoutExtension(java_arguments.0) };
    }
    

    // throws Exception
    pub fn getWithoutExtensionWithAbPath(&mut self, mut abPath: Option<Rc<RefCell<dyn crate::org::allbinary::logic::io::path::AbPath::AbPathDyn>>>) -> String {
        return { let java_arguments = (jcall!(abPath).toString(),); self.getWithoutExtension(java_arguments.0) };
    }
    

    // throws Exception
    pub fn getWithoutExtension(&mut self, mut filePath: String) -> String {
        let mut indexOfFileExtensionDelmiter: i32 = jcall!(self.abPathData).getExtensionIndex(filePath.clone());
        let mut pathWithoutExtension: String = filePath.clone();
        if indexOfFileExtensionDelmiter >= 0 {
            pathWithoutExtension = { let java_value = (filePath[(0) as usize..(indexOfFileExtensionDelmiter) as usize].to_string()).clone(); java_value };
        }
        return pathWithoutExtension.clone();
    }
    

    pub fn isValid(&mut self, mut path: String) -> bool {
        if self.isValidStart(path.clone()) {
            if self.isValidEnd(path.clone()) {
                return true;
            }
        }
        return false;
    }
    

    pub fn isValidStart(&mut self, mut path: String) -> bool {
        if path.chars().nth((0) as usize).unwrap() == ({ let java_field = jcall!(self.abPathData).SEPARATORCHAR.clone(); java_field }) || path.chars().nth((0) as usize).unwrap() == '.' {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn isValidEnd(&mut self, mut path: String) -> bool {
        let mut stringValidationUtil: Option<Rc<RefCell<StringValidationUtil>>> = StringValidationUtil::getInstance();
        if jcall!(stringValidationUtil).isEmpty(path.clone()) {
            return false;
        }
        if path.chars().nth(((path.chars().count() as i32) - 1) as usize).unwrap() == ({ let java_field = jcall!(self.abPathData).SEPARATORCHAR.clone(); java_field }) {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn adjustStart(&mut self, mut path: String) -> String {
        if !self.isValidStart(path.clone()) {
            path = { let java_value = (format!("{}{}", ({ let java_field = jcall!(self.abPathData).SEPARATOR.clone(); java_field }), path)).clone(); java_value };
        }
        return path.clone();
    }
    

    pub fn adjustEnd(&mut self, mut path: String) -> String {
        if !self.isValidEnd(path.clone()) {
            path = { let java_value = (format!("{}{}", path, ({ let java_field = jcall!(self.abPathData).SEPARATOR.clone(); java_field }))).clone(); java_value };
        }
        return path.clone();
    }
    

    pub fn adjust(&mut self, mut path: String) -> String {
        let mut stringValidationUtil: Option<Rc<RefCell<StringValidationUtil>>> = StringValidationUtil::getInstance();
        if jcall!(stringValidationUtil).isEmpty(path.clone()) {
            return ({ let java_field = jcall!(self.abPathData).SEPARATOR.clone(); java_field }).clone();
        }
        if path.find(&String::from("\\")).map(|index| index as i32).unwrap_or(-1) >= 0 {
            path = { let java_value = (path.replace(&('\\').to_string(), &(({ let java_field = jcall!(self.abPathData).SEPARATORCHAR.clone(); java_field })).to_string())).clone(); java_value };
        }
        return path.clone();
    }
    

    // throws Exception
    pub fn removeNameFromPath(&mut self, mut path: String) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::io::path::AbPath::AbPathDyn>>> {
        let mut endIndex: i32 = path.rfind(&({ let java_field = jcall!(self.abPathData).SEPARATOR.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1);
        if endIndex < 0 {
            endIndex = { let java_value = (path.rfind(({ let java_field = jcall!(self.filePathData).SEPARATORCHAR.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1)).clone(); java_value };
        }
        if endIndex < 0 {
            return AbPath::createAbPath();
        }
        if (path.chars().count() as i32) == endIndex + 1 {
            return { let java_arguments = (path[(0) as usize..(endIndex - 1) as usize].to_string(),); self.removeNameFromPath(java_arguments.0) };
        } else {
            let mut pathWithoutName: String = path[(0) as usize..(endIndex) as usize].to_string();
            return AbPath::new(pathWithoutName.clone(), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::io::path::AbPath::AbPathDyn>>);
        }
    }
}

