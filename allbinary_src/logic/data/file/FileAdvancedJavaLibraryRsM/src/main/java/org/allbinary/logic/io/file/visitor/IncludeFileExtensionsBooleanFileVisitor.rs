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
// package org.allbinary.logic.io.file.visitor
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::io::file::AbFile::AbFile;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use super::BooleanFileVisitor::BooleanFileVisitor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct IncludeFileExtensionsBooleanFileVisitor {
    pub base: BooleanFileVisitor,
}


impl IncludeFileExtensionsBooleanFileVisitor {
    

    pub fn new_struct(mut filterStringBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Self {
        let mut this = Self {
            base: BooleanFileVisitor::new_struct(filterStringBasicArrayList.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut filterStringBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(filterStringBasicArrayList))))
    }
    

    pub fn visit(&mut self, mut file: Option<Rc<RefCell<AbFile>>>) -> Option<bool> {
        if ({ let java_value = jcall!(self.getFilterStringBasicArrayList()).size(); java_value }) == 0 {
            return false;
        }
        return { let java_arguments = (file.clone(),); self.base.visit_AbFile(java_arguments.0) };
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn visit2(&mut self, mut file: Option<Rc<RefCell<AbFile>>>, mut fileNameString: String) -> Option<bool> {
        let mut fileNameAndExtension: String = jcall!(file).getPath();
        if (fileNameAndExtension.chars().count() as i32) > (fileNameString.chars().count() as i32) {
            let mut startIndex: i32 = (fileNameAndExtension.chars().count() as i32) - (fileNameString.chars().count() as i32);
            let mut fileName: String = fileNameAndExtension[(startIndex.clone()) as usize..].to_string();
            if (fileName.cmp(&fileNameString.clone()) as i32) == 0 {
                return true;
            }
        }
        return false;
    }
}
impl std::ops::Deref for IncludeFileExtensionsBooleanFileVisitor {
    type Target = BooleanFileVisitor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for IncludeFileExtensionsBooleanFileVisitor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait IncludeFileExtensionsBooleanFileVisitorDyn: crate::org::allbinary::logic::io::file::visitor::BooleanFileVisitor::BooleanFileVisitorDyn {
    fn as_IncludeFileExtensionsBooleanFileVisitor(&self) -> &IncludeFileExtensionsBooleanFileVisitor;
    fn as_IncludeFileExtensionsBooleanFileVisitor_mut(&mut self) -> &mut IncludeFileExtensionsBooleanFileVisitor;
    fn visit(&mut self, mut file: Option<Rc<RefCell<AbFile>>>) -> Option<bool> { IncludeFileExtensionsBooleanFileVisitor::visit(self.as_IncludeFileExtensionsBooleanFileVisitor_mut(), file) }
}
impl IncludeFileExtensionsBooleanFileVisitorDyn for IncludeFileExtensionsBooleanFileVisitor {
    fn as_IncludeFileExtensionsBooleanFileVisitor(&self) -> &IncludeFileExtensionsBooleanFileVisitor { self }
    fn as_IncludeFileExtensionsBooleanFileVisitor_mut(&mut self) -> &mut IncludeFileExtensionsBooleanFileVisitor { self }
}

impl crate::org::allbinary::logic::io::file::visitor::BooleanFileVisitor::BooleanFileVisitorDyn for IncludeFileExtensionsBooleanFileVisitor {
    fn as_BooleanFileVisitor(&self) -> &crate::org::allbinary::logic::io::file::visitor::BooleanFileVisitor::BooleanFileVisitor { &self.base }
    fn as_BooleanFileVisitor_mut(&mut self) -> &mut crate::org::allbinary::logic::io::file::visitor::BooleanFileVisitor::BooleanFileVisitor { &mut self.base }
    fn visit2(&mut self, mut file: Option<Rc<RefCell<AbFile>>>, mut fileNameString: String) -> Option<bool> { Self::visit2(self, file, fileNameString) }
}


