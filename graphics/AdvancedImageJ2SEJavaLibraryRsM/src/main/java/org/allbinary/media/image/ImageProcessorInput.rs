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
// package org.allbinary.media.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
use crate::java::io::File::File;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageProcessorInput {
    pub bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>>,
    pub files: Vec<Option<Rc<RefCell<File>>>>,
}


impl ImageProcessorInput {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut files: Vec<Option<Rc<RefCell<File>>>>, mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>>) -> Self {
        let mut this = Self {
            bufferedImageArray: Vec::new(),
            files: Vec::new(),
        };
        // super(...) is in the struct literal above
        this.bufferedImageArray = bufferedImageArray.clone();
        this.files = files.clone();
        this
    }

    pub fn new(mut files: Vec<Option<Rc<RefCell<File>>>>, mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(files, bufferedImageArray))))
    }
    

    pub fn getBufferedImageArray(&mut self) -> Vec<Option<Rc<RefCell<BufferedImage>>>> {
        return self.bufferedImageArray.clone();
    }
    

    pub fn getFiles(&mut self) -> Vec<Option<Rc<RefCell<File>>>> {
        return self.files.clone();
    }
}

